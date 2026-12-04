//! The Markdown reports kept in the sync repository, so it can be read on GitHub without
//! codeclock:
//!
//! - `README.md`: this week (GitHub shows it on the repository's front page);
//! - `reports/README.md`: every week, by year, with its total;
//! - `reports/<YYYY>/<YYYY>-W<WW>.md`: one ISO week (Monday to Sunday) each.
//!
//! They count every machine's time. Every machine writes them, from its own database, after
//! it has read the other machines' changes, so they are rebuilt whole on every sync: a git
//! conflict in them never matters (`sync` lets either side win, then rebuilds). The text has
//! no timestamp of its own, so a sync with nothing new changes no file.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::Result;
use chrono::{Datelike, Duration, Local, NaiveDate, NaiveTime, TimeZone};

use crate::report::fmt_dur;
use crate::store::{Block, Store};

/// The paths the reports live in, for `git add`.
pub const PATHS: [&str; 2] = ["README.md", "reports"];

/// Monday of the week `day` is in.
pub fn monday_of(day: NaiveDate) -> NaiveDate {
    day - Duration::days(day.weekday().num_days_from_monday() as i64)
}

/// `2026/2026-W49.md`, with the ISO week-numbering year (a week that starts in December can
/// belong to the next year).
pub fn week_path(monday: NaiveDate) -> String {
    let w = monday.iso_week();
    format!("{0}/{0}-W{1:02}.md", w.year(), w.week())
}

fn midnight(day: NaiveDate) -> i64 {
    let dt = day.and_time(NaiveTime::MIN);
    Local.from_local_datetime(&dt).earliest().map(|d| d.timestamp()).unwrap_or_else(|| dt.and_utc().timestamp())
}

fn local_day(ts: i64) -> NaiveDate {
    Local.timestamp_opt(ts, 0).earliest().map(|d| d.date_naive()).unwrap_or_default()
}

fn hm(ts: i64) -> String {
    Local.timestamp_opt(ts, 0).earliest().map(|d| d.format("%H:%M").to_string()).unwrap_or_default()
}

fn clip(b: &Block, from: i64, to: i64) -> i64 {
    (b.end.min(to) - b.start.max(from)).max(0)
}

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if "\\`*_{}[]<>|#".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn row(cells: &[String]) -> String {
    format!("| {} |", cells.join(" | "))
}

fn dur_or_blank(secs: i64) -> String {
    if secs > 0 { fmt_dur(secs) } else { String::new() }
}

/// Sorted by time, largest first, then by name.
fn ranked(map: BTreeMap<&str, i64>) -> Vec<(&str, i64)> {
    let mut v: Vec<_> = map.into_iter().filter(|(_, s)| *s > 0).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    v
}

/// For blocks without a session: how long after a run of a project a block of it still
/// joins that run, with other projects in between.
const RUN_GAP: i64 = 30 * 60;

/// One session's blocks in one day, clipped to the day, as the dashboard groups them.
/// Blocks counted before sessions existed join the run of the same project, editor and
/// machine right before them, or the one they come back to within `RUN_GAP`. `secs` is the
/// sum of the blocks, never the span, so the time in between is not counted twice.
struct Run<'a> {
    session: Option<&'a str>,
    project: &'a str,
    editor: &'a str,
    machine: &'a str,
    start: i64,
    end: i64,
    secs: i64,
    n: usize,
}

/// A day: its date, its time, its time per machine, its runs.
type Day<'a> = (NaiveDate, i64, BTreeMap<&'a str, i64>, Vec<Run<'a>>);

/// One week's numbers. `blocks` overlap the week, oldest first.
struct Week<'a> {
    monday: NaiveDate,
    total: i64,
    machines: Vec<(&'a str, i64)>,
    projects: Vec<(&'a str, i64, BTreeMap<&'a str, i64>)>,
    days: Vec<Day<'a>>,
}

impl<'a> Week<'a> {
    fn new(monday: NaiveDate, blocks: &[&'a Block]) -> Self {
        let (from, to) = (midnight(monday), midnight(monday + Duration::days(7)));
        let mut machines = BTreeMap::new();
        let mut projects: BTreeMap<&str, (i64, BTreeMap<&str, i64>)> = BTreeMap::new();
        for b in blocks {
            let s = clip(b, from, to);
            *machines.entry(b.machine.as_str()).or_default() += s;
            let p = projects.entry(&b.project).or_default();
            p.0 += s;
            *p.1.entry(&b.machine).or_default() += s;
        }
        let machines = ranked(machines);
        let mut projects: Vec<_> = projects.into_iter().filter(|p| p.1.0 > 0).map(|(n, (s, by))| (n, s, by)).collect();
        projects.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));

        let mut days = Vec::new();
        for i in 0..7 {
            let day = monday + Duration::days(i);
            let (a, z) = (midnight(day), midnight(day + Duration::days(1)));
            let mut by = BTreeMap::new();
            let mut runs: Vec<Run> = Vec::new();
            for b in blocks.iter().filter(|b| clip(b, a, z) > 0) {
                let secs = clip(b, a, z);
                *by.entry(b.machine.as_str()).or_default() += secs;
                let (start, end) = (b.start.max(a), b.end.min(z));
                let last = runs.len().wrapping_sub(1);
                let session = b.session.as_deref();
                let joins = runs
                    .iter()
                    .rposition(|r| {
                        r.session == session
                            && (session.is_some()
                                || (r.project == b.project && r.editor == b.editor && r.machine == b.machine))
                    })
                    .filter(|&i| session.is_some() || i == last || start - runs[i].end <= RUN_GAP);
                match joins {
                    Some(i) => {
                        let r = &mut runs[i];
                        r.end = r.end.max(end);
                        r.secs += secs;
                        r.n += 1;
                    }
                    None => runs.push(Run { session, project: &b.project, editor: &b.editor, machine: &b.machine, start, end, secs, n: 1 }),
                }
            }
            let secs = by.values().sum();
            days.push((day, secs, by, runs));
        }
        let total = machines.iter().map(|m| m.1).sum();
        Week { monday, total, machines, projects, days }
    }

    fn worked(&self) -> usize {
        self.days.iter().filter(|d| d.1 > 0).count()
    }

    fn dates(&self) -> String {
        let sunday = self.monday + Duration::days(6);
        if self.monday.month() == sunday.month() {
            format!("{} – {}", self.monday.format("%-d"), sunday.format("%-d %B %Y"))
        } else if self.monday.year() == sunday.year() {
            format!("{} – {}", self.monday.format("%-d %B"), sunday.format("%-d %B %Y"))
        } else {
            format!("{} – {}", self.monday.format("%-d %B %Y"), sunday.format("%-d %B %Y"))
        }
    }

    /// Everything below the title and the links.
    fn body(&self) -> Vec<String> {
        let mut out = Vec::new();
        let worked = self.worked();
        out.push(row(&["Total".into(), "Days worked".into(), "Projects".into(), "Daily average".into()]));
        out.push(row(&["---".into(), "---".into(), "---".into(), "---".into()]));
        out.push(row(&[
            fmt_dur(self.total),
            worked.to_string(),
            self.projects.len().to_string(),
            fmt_dur(if worked > 0 { self.total / worked as i64 } else { 0 }),
        ]));
        out.push(String::new());
        if self.total == 0 {
            out.push("No time this week yet.".into());
            out.push(String::new());
            return out;
        }
        // One column per machine, only when there is more than one.
        let cols: Vec<&str> = if self.machines.len() > 1 { self.machines.iter().map(|m| m.0).collect() } else { vec![] };
        let heads = |first: &str, last: &[&str]| {
            let mut h = vec![first.to_string()];
            h.extend(last.iter().map(|s| s.to_string()));
            h.extend(cols.iter().map(|c| esc(c)));
            let mut a = vec!["---".to_string()];
            a.extend(std::iter::repeat_n("---:".to_string(), h.len() - 1));
            [row(&h), row(&a)]
        };

        if !cols.is_empty() {
            out.push("## Machines".into());
            out.push(String::new());
            out.push(row(&["Machine".into(), "Time".into(), "Share".into()]));
            out.push(row(&["---".into(), "---:".into(), "---:".into()]));
            for (m, s) in &self.machines {
                out.push(row(&[esc(m), fmt_dur(*s), share(*s, self.total)]));
            }
            out.push(String::new());
        }

        out.push("## Projects".into());
        out.push(String::new());
        out.extend(heads("Project", &["Time", "Share"]));
        for (p, s, by) in &self.projects {
            let mut r = vec![esc(p), fmt_dur(*s), share(*s, self.total)];
            r.extend(cols.iter().map(|c| dur_or_blank(by.get(c).copied().unwrap_or(0))));
            out.push(row(&r));
        }
        out.push(String::new());

        out.push("## Days".into());
        out.push(String::new());
        out.extend(heads("Day", &["Time"]));
        for (day, secs, by, _) in &self.days {
            let mut r = vec![day.format("%A %-d %B").to_string(), dur_or_blank(*secs)];
            r.extend(cols.iter().map(|c| dur_or_blank(by.get(c).copied().unwrap_or(0))));
            out.push(row(&r));
        }
        out.push(String::new());

        out.push("## Blocks".into());
        for (day, _, _, runs) in self.days.iter().filter(|d| !d.3.is_empty()) {
            out.push(String::new());
            out.push(format!("### {}", day.format("%A %-d %B")));
            out.push(String::new());
            let mut h = vec!["Time".to_string(), "Duration".into(), "Project".into(), "Editor".into()];
            let mut a = vec!["---".to_string(), "---:".into(), "---".into(), "---".into()];
            if !cols.is_empty() {
                h.push("Machine".into());
                a.push("---".into());
            }
            out.push(row(&h));
            out.push(row(&a));
            for r in runs {
                let n = if r.n > 1 { format!(" ({} blocks)", r.n) } else { String::new() };
                let mut c = vec![format!("{} – {}{n}", hm(r.start), hm(r.end)), fmt_dur(r.secs), esc(r.project), esc(r.editor)];
                if !cols.is_empty() {
                    c.push(esc(r.machine));
                }
                out.push(row(&c));
            }
        }
        out.push(String::new());
        out
    }
}

fn share(s: i64, total: i64) -> String {
    format!("{}%", if total > 0 { (100 * s + total / 2) / total } else { 0 })
}

const FOOTER: &str = "_Written by codeclock on every sync, from every machine's time._";

fn finish(mut lines: Vec<String>) -> String {
    lines.push(FOOTER.into());
    lines.push(String::new());
    lines.join("\n")
}

/// `reports/<YYYY>/<YYYY>-W<WW>.md`.
fn week_page(w: &Week, prev: Option<NaiveDate>, next: Option<NaiveDate>) -> String {
    let iso = w.monday.iso_week();
    let mut links = vec!["[This week](../../README.md)".to_string(), "[All weeks](../README.md)".into()];
    if let Some(p) = prev {
        links.push(format!("[‹ Week {}](../{})", p.iso_week().week(), week_path(p)));
    }
    if let Some(n) = next {
        links.push(format!("[Week {} ›](../{})", n.iso_week().week(), week_path(n)));
    }
    let mut out = vec![format!("# codeclock · week {}, {}", iso.week(), iso.year()), String::new(), w.dates(), String::new()];
    out.push(links.join(" · "));
    out.push(String::new());
    out.extend(w.body());
    finish(out)
}

/// `README.md`: this week.
fn front_page(w: &Week, has_page: bool, last: Option<NaiveDate>) -> String {
    let iso = w.monday.iso_week();
    let mut links = vec!["[All weeks](reports/README.md)".to_string()];
    if let Some(l) = last {
        links.push(format!("[Last week](reports/{})", week_path(l)));
    }
    if has_page {
        links.push(format!("[This week's page](reports/{})", week_path(w.monday)));
    }
    let mut out = vec![
        format!("# codeclock · this week (week {}, {})", iso.week(), iso.year()),
        String::new(),
        w.dates(),
        String::new(),
        links.join(" · "),
        String::new(),
    ];
    out.extend(w.body());
    finish(out)
}

/// `reports/README.md`: every week with time, newest first, by year.
fn index_page(weeks: &[Week]) -> String {
    let mut out = vec!["# codeclock · all weeks".to_string(), String::new(), "[This week](../README.md)".into(), String::new()];
    if weeks.is_empty() {
        out.push("No time recorded yet.".into());
        out.push(String::new());
        return finish(out);
    }
    let mut years: BTreeMap<i32, Vec<&Week>> = BTreeMap::new();
    for w in weeks {
        years.entry(w.monday.iso_week().year()).or_default().push(w);
    }
    for (year, ws) in years.iter().rev() {
        let total: i64 = ws.iter().map(|w| w.total).sum();
        out.push(format!("## {year} · {}", fmt_dur(total)));
        out.push(String::new());
        out.push(row(&["Week".into(), "Dates".into(), "Total".into(), "Days".into(), "Top project".into()]));
        out.push(row(&["---".into(), "---".into(), "---:".into(), "---:".into(), "---".into()]));
        for w in ws.iter().rev() {
            out.push(row(&[
                format!("[Week {}]({})", w.monday.iso_week().week(), week_path(w.monday)),
                w.dates(),
                fmt_dur(w.total),
                w.worked().to_string(),
                w.projects.first().map(|p| esc(p.0)).unwrap_or_default(),
            ]));
        }
        out.push(String::new());
    }
    finish(out)
}

/// Writes `text` to `path` unless it already holds it. Returns whether it wrote.
fn put(path: &Path, text: &str) -> Result<bool> {
    if fs::read_to_string(path).ok().as_deref() == Some(text) {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)?;
    Ok(true)
}

/// Rebuilds every report in the repository at `dir` from the database. Returns whether any
/// file changed.
pub fn update(store: &Store, dir: &Path, today: NaiveDate) -> Result<bool> {
    let all = store.blocks(i64::MIN / 2, i64::MAX / 2)?;
    let mut by_week: BTreeMap<NaiveDate, Vec<&Block>> = BTreeMap::new();
    for b in &all {
        let (mut m, last) = (monday_of(local_day(b.start)), monday_of(local_day(b.end - 1)));
        while m <= last {
            by_week.entry(m).or_default().push(b);
            m += Duration::days(7);
        }
    }
    let weeks: Vec<Week> = by_week.iter().map(|(m, bs)| Week::new(*m, bs)).filter(|w| w.total > 0).collect();

    let mut changed = false;
    let reports = dir.join("reports");
    let mut keep = BTreeSet::new();
    for (i, w) in weeks.iter().enumerate() {
        let prev = i.checked_sub(1).map(|j| weeks[j].monday);
        let next = weeks.get(i + 1).map(|n| n.monday);
        let path = reports.join(week_path(w.monday));
        changed |= put(&path, &week_page(w, prev, next))?;
        keep.insert(path);
    }
    // Weeks that no longer have time (their blocks were deleted) lose their page.
    if let Ok(years) = fs::read_dir(&reports) {
        for y in years.flatten().filter(|y| y.path().is_dir()) {
            for f in fs::read_dir(y.path())?.flatten() {
                let p = f.path();
                let is_week = p.extension().is_some_and(|x| x == "md") && p.to_string_lossy().contains("-W");
                if is_week && !keep.contains(&p) {
                    fs::remove_file(&p)?;
                    changed = true;
                }
            }
            let _ = fs::remove_dir(y.path()); // only when empty
        }
    }
    changed |= put(&reports.join("README.md"), &index_page(&weeks))?;

    let monday = monday_of(today);
    let current = weeks.iter().find(|w| w.monday == monday);
    let empty = Week::new(monday, &[]);
    let last = weeks.iter().rev().map(|w| w.monday).find(|m| *m < monday);
    changed |= put(&dir.join("README.md"), &front_page(current.unwrap_or(&empty), current.is_some(), last))?;
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Sink;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn read(p: std::path::PathBuf) -> String {
        fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
    }

    #[test]
    fn switching_back_and_forth_joins_runs() {
        let tmp = tempfile::tempdir().unwrap();
        let mut s = Store::open(&tmp.path().join("a.db")).unwrap();
        let monday = d(2026, 11, 30);
        let m = |min: i64| midnight(monday) + 9 * 3600 + min * 60;
        for (p, a, z) in [("shop", 0, 12), ("api", 12, 13), ("shop", 13, 40), ("api", 40, 41), ("shop", 41, 65), ("shop", 120, 130)] {
            let id = s.open_block(p, "VS Code", m(a)).unwrap();
            s.set_end(id, m(z)).unwrap();
        }
        let blocks = s.blocks(m(0), m(200)).unwrap();
        let refs: Vec<&Block> = blocks.iter().collect();
        let w = Week::new(monday, &refs);
        let runs: Vec<_> = w.days[0].3.iter().map(|r| (r.project, hm(r.start), hm(r.end), r.secs / 60, r.n)).collect();
        assert_eq!(
            runs,
            vec![
                ("shop", "09:00".into(), "10:05".into(), 63, 3),
                ("api", "09:12".into(), "09:41".into(), 2, 2),
                // 55 minutes after shop's run, with api's run in between: a new run.
                ("shop", "11:00".into(), "11:10".into(), 10, 1),
            ]
        );
        assert_eq!(w.total, 75 * 60, "the sum of the blocks, nothing counted twice");
    }

    #[test]
    fn weeks_and_paths() {
        assert_eq!(monday_of(d(2026, 12, 4)), d(2026, 11, 30));
        assert_eq!(monday_of(d(2026, 11, 30)), d(2026, 11, 30));
        assert_eq!(monday_of(d(2026, 12, 6)), d(2026, 11, 30));
        assert_eq!(week_path(d(2026, 11, 30)), "2026/2026-W49.md");
        // 29 Dec 2025 starts week 1 of 2026.
        assert_eq!(week_path(d(2025, 12, 29)), "2026/2026-W01.md");
    }

    #[test]
    fn front_page_index_and_week_pages() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("repo");
        let mut s = Store::open(&tmp.path().join("a.db")).unwrap();
        let monday = d(2026, 11, 30);
        let at = |day: i64, h: i64| midnight(monday + Duration::days(day)) + h * 3600;
        let add = |s: &mut Store, machine: &str, project: &str, from: i64, to: i64| {
            s.set_machine(machine);
            let id = s.open_block(project, "VS Code", from).unwrap();
            s.set_end(id, to).unwrap();
        };
        add(&mut s, "laptop-linux", "shop", at(-7, 9), at(-7, 10)); // last week
        add(&mut s, "laptop-linux", "shop", at(0, 9), at(0, 11));
        add(&mut s, "laptop-linux", "shop", at(0, 11), at(0, 12));
        add(&mut s, "desktop-windows", "codeclock", at(1, 9), at(1, 10));

        assert!(update(&s, &dir, monday + Duration::days(3)).unwrap());
        let front = read(dir.join("README.md"));
        assert!(front.contains("# codeclock · this week (week 49, 2026)"), "{front}");
        assert!(front.contains("| shop | 3h 00m | 75% | 3h 00m |  |"), "{front}");
        assert!(front.contains("| laptop-linux | 3h 00m | 75% |"), "{front}");
        assert!(front.contains("09:00 – 12:00 (2 blocks)"), "{front}");
        assert!(front.contains("[Last week](reports/2026/2026-W48.md)"), "{front}");
        assert_eq!(read(dir.join("reports/2026/2026-W49.md")).lines().nth(2), Some("30 November – 6 December 2026"));
        let w48 = read(dir.join("reports/2026/2026-W48.md"));
        assert!(w48.contains("[Week 49 ›](../2026/2026-W49.md)"), "{w48}");
        assert!(!w48.contains("## Machines"), "one machine, no machine columns: {w48}");
        let index = read(dir.join("reports/README.md"));
        let w49 = index.find("[Week 49]").unwrap();
        assert!(w49 < index.find("[Week 48]").unwrap(), "newest first: {index}");
        assert!(index.contains("## 2026 · 5h 00m"), "{index}");

        // Nothing new: no file changes.
        assert!(!update(&s, &dir, monday + Duration::days(4)).unwrap());

        // Next week: README shows an empty week, week 49 is still there.
        assert!(update(&s, &dir, monday + Duration::days(7)).unwrap());
        let front = read(dir.join("README.md"));
        assert!(front.contains("week 50") && front.contains("No time this week yet."), "{front}");
        assert!(front.contains("[Last week](reports/2026/2026-W49.md)"), "{front}");

        // A week whose blocks are all deleted loses its page and its line in the index.
        let old = s.blocks(at(-7, 0), at(-6, 0)).unwrap()[0].id;
        s.delete_block(old).unwrap();
        assert!(update(&s, &dir, monday + Duration::days(7)).unwrap());
        assert!(!dir.join("reports/2026/2026-W48.md").exists());
        assert!(!read(dir.join("reports/README.md")).contains("Week 48"));
    }
}
