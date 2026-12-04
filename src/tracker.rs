//! The counting rules, independent of where the signals come from.
//!
//! - Time counts while an editor from the list has focus, the screen is unlocked and the
//!   keyboard or mouse were used less than `idle_timeout` ago.
//! - Pauses shorter than the timeout count; once a pause reaches the timeout, the whole pause
//!   is taken off (the block ends at the last input).
//! - A gap between samples much longer than the sample interval (suspend, a frozen process)
//!   is never counted.
//! - Coming back to the same project in the same editor within `RESUME_GAP` of the last
//!   block carries that block on, so a quick look at the terminal or the browser does not
//!   split the work; that short absence counts.
//! - Focus on another project's editor for less than `min_switch` does not switch: that
//!   passing look (an Alt+Tab through it) counts for the project being worked on. A real
//!   switch starts where the new project got focus.
//! - Switching back and forth between projects keeps each one's session (see
//!   `Sink::open_block`); each second still counts for one project only.

use anyhow::Result;

use crate::store::Sink;

/// Longest absence from the editor after which the previous block is carried on.
pub const RESUME_GAP: i64 = 120;

/// What the samplers saw at one instant.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Observation {
    /// The project and editor of the focused window, when it is an editor from the list
    /// working inside a known project.
    pub work: Option<Work>,
    /// Seconds since the last keyboard or mouse input; `None` when no idle source works.
    pub idle_secs: Option<u64>,
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Work {
    pub project: String,
    pub editor: String,
}

#[derive(Debug, Clone)]
struct Current {
    id: i64,
    project: String,
    start: i64,
    end: i64,
}

/// Another project with focus, not long enough yet to switch to it.
#[derive(Debug, Clone)]
struct Pending {
    project: String,
    since: i64,
}

pub struct Tracker {
    idle_timeout: i64,
    max_gap: i64,
    min_switch: i64,
    current: Option<Current>,
    pending: Option<Pending>,
    last_tick: Option<i64>,
}

impl Tracker {
    pub fn new(idle_timeout_secs: u64, sample_secs: u64) -> Self {
        Tracker {
            idle_timeout: idle_timeout_secs as i64,
            // Up to a few missed samples is jitter; more than that is a suspend.
            max_gap: (sample_secs as i64 * 4).max(30),
            min_switch: 0,
            current: None,
            pending: None,
            last_tick: None,
        }
    }

    /// Focus on another project shorter than this does not switch to it.
    pub fn with_min_switch(mut self, secs: u64) -> Self {
        self.min_switch = secs as i64;
        self
    }

    /// The project being counted right now, if any.
    pub fn current_project(&self) -> Option<&str> {
        self.current.as_ref().map(|c| c.project.as_str())
    }

    /// The id of the block being extended right now, if any.
    pub fn current_block(&self) -> Option<i64> {
        self.current.as_ref().map(|c| c.id)
    }

    pub fn tick(&mut self, now: i64, obs: &Observation, sink: &mut dyn Sink) -> Result<()> {
        let idle = obs.idle_secs.unwrap_or(0) as i64;
        let last_input = now - idle;
        let suspended = self.last_tick.is_some_and(|t| now - t > self.max_gap);
        self.last_tick = Some(now);

        if suspended {
            // The block ends where the last sample before the gap left it.
            self.current = None;
        }

        let active = !obs.locked && idle < self.idle_timeout && obs.work.is_some();
        let project = obs.work.as_ref().map(|w| w.project.as_str());
        // Where a new block starts: now, or where a confirmed switch began.
        let mut start = now;

        if let Some(cur) = &mut self.current {
            let other = active && project != Some(cur.project.as_str());
            if other && self.min_switch > 0 {
                let p = project.expect("active implies work");
                let since = match &self.pending {
                    Some(pend) if pend.project == p => pend.since,
                    _ => now,
                };
                if now - since < self.min_switch {
                    // A passing look so far: it counts for the current project.
                    self.pending = Some(Pending { project: p.to_string(), since });
                    cur.end = now;
                    sink.set_end(cur.id, now)?;
                    return Ok(());
                }
                // A real switch: the current block ends where it began.
                sink.set_end(cur.id, since.max(cur.start))?;
                self.current = None;
                start = since;
            }
        }
        self.pending = None;

        // Close the running block when work stops or moves to another project.
        if let Some(cur) = &self.current {
            let same = active && project == Some(cur.project.as_str());
            if !same {
                if idle >= self.idle_timeout {
                    // The pause reached the limit: none of it counts.
                    let end = last_input.clamp(cur.start, cur.end);
                    sink.set_end(cur.id, end)?;
                }
                self.current = None;
            }
        }

        if active {
            let work = obs.work.as_ref().expect("active implies work");
            match &mut self.current {
                Some(cur) => {
                    cur.end = now;
                    sink.set_end(cur.id, now)?;
                }
                None => {
                    // Never carry a block on across a suspend.
                    let resumed = if suspended {
                        None
                    } else {
                        sink.resumable(&work.project, &work.editor, start - RESUME_GAP)?
                    };
                    let id = match resumed {
                        Some(id) => id,
                        None => sink.open_block(&work.project, &work.editor, start)?,
                    };
                    sink.set_end(id, now)?;
                    self.current = Some(Current { id, project: work.project.clone(), start, end: now });
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;

    fn work(p: &str) -> Observation {
        Observation {
            work: Some(Work { project: p.into(), editor: "VS Code".into() }),
            idle_secs: Some(0),
            locked: false,
        }
    }

    fn idle(mut o: Observation, secs: u64) -> Observation {
        o.idle_secs = Some(secs);
        o
    }

    /// Runs one observation every 5 s from `from` to `to` (inclusive).
    fn run(t: &mut Tracker, s: &mut Store, from: i64, to: i64, f: impl Fn(i64) -> Observation) {
        let mut now = from;
        while now <= to {
            t.tick(now, &f(now), s).unwrap();
            now += 5;
        }
    }

    #[test]
    fn steady_work_counts_fully() {
        let (mut t, mut s) = (Tracker::new(300, 5), Store::in_memory().unwrap());
        run(&mut t, &mut s, 0, 600, |_| work("shop"));
        assert_eq!(s.project_total("shop").unwrap(), 600);
    }

    #[test]
    fn short_pause_counts() {
        let (mut t, mut s) = (Tracker::new(300, 5), Store::in_memory().unwrap());
        // Typing until 100, then reading without input for 4 minutes, then typing again.
        run(&mut t, &mut s, 0, 400, |now| {
            if now <= 100 { work("shop") } else if now < 340 { idle(work("shop"), (now - 100) as u64) } else { work("shop") }
        });
        assert_eq!(s.project_total("shop").unwrap(), 400);
    }

    #[test]
    fn long_pause_is_taken_off_entirely() {
        let (mut t, mut s) = (Tracker::new(300, 5), Store::in_memory().unwrap());
        // Last input at 100, editor left focused and untouched until 1000.
        run(&mut t, &mut s, 0, 1000, |now| {
            if now <= 100 { work("shop") } else { idle(work("shop"), (now - 100) as u64) }
        });
        assert_eq!(s.project_total("shop").unwrap(), 100);
    }

    #[test]
    fn other_windows_and_lock_do_not_count() {
        let (mut t, mut s) = (Tracker::new(300, 5), Store::in_memory().unwrap());
        run(&mut t, &mut s, 0, 300, |now| {
            if now < 100 {
                work("shop")
            } else if now < 200 {
                Observation { work: None, idle_secs: Some(0), locked: false } // testing in the browser
            } else {
                let mut o = work("shop");
                o.locked = true;
                o
            }
        });
        assert_eq!(s.project_total("shop").unwrap(), 95);
    }

    fn away() -> Observation {
        Observation { work: None, idle_secs: Some(0), locked: false }
    }

    #[test]
    fn short_absence_carries_the_block_on() {
        let (mut t, mut s) = (Tracker::new(300, 5), Store::in_memory().unwrap());
        // A minute in the terminal between two stretches of editing.
        run(&mut t, &mut s, 0, 300, |now| if (100..160).contains(&now) { away() } else { work("shop") });
        let blocks = s.blocks(0, 1000).unwrap();
        assert_eq!(blocks.len(), 1);
        assert_eq!((blocks[0].start, blocks[0].end), (0, 300));
        assert_eq!(t.current_block(), Some(blocks[0].id));
    }

    #[test]
    fn long_absence_starts_a_new_block() {
        let (mut t, mut s) = (Tracker::new(300, 5), Store::in_memory().unwrap());
        run(&mut t, &mut s, 0, 500, |now| if (100..300).contains(&now) { away() } else { work("shop") });
        assert_eq!(s.blocks(0, 1000).unwrap().len(), 2);
        assert_eq!(s.project_total("shop").unwrap(), 95 + 200);
    }

    #[test]
    fn another_project_in_between_is_not_merged_over() {
        let (mut t, mut s) = (Tracker::new(300, 5), Store::in_memory().unwrap());
        run(&mut t, &mut s, 0, 150, |now| match now {
            0..50 => work("shop"),
            50..100 => work("web"),
            _ => work("shop"),
        });
        assert_eq!(s.blocks(0, 1000).unwrap().len(), 3);
    }

    #[test]
    fn a_restart_carries_the_block_on() {
        let mut s = Store::in_memory().unwrap();
        run(&mut Tracker::new(300, 5), &mut s, 0, 100, |_| work("shop"));
        run(&mut Tracker::new(300, 5), &mut s, 130, 200, |_| work("shop"));
        assert_eq!(s.blocks(0, 1000).unwrap().len(), 1);
        assert_eq!(s.project_total("shop").unwrap(), 200);
    }

    #[test]
    fn switching_projects_splits_time() {
        let (mut t, mut s) = (Tracker::new(300, 5), Store::in_memory().unwrap());
        run(&mut t, &mut s, 0, 200, |now| if now < 100 { work("shop") } else { work("web") });
        assert_eq!(s.project_total("shop").unwrap(), 95);
        assert_eq!(s.project_total("web").unwrap(), 100);
        assert_eq!(t.current_project(), Some("web"));
    }

    #[test]
    fn a_passing_look_at_another_project_does_not_switch() {
        let (mut t, mut s) = (Tracker::new(300, 5).with_min_switch(10), Store::in_memory().unwrap());
        // Two samples (5 s) on web, then back to shop.
        run(&mut t, &mut s, 0, 200, |now| if (100..110).contains(&now) { work("web") } else { work("shop") });
        assert_eq!(s.project_total("shop").unwrap(), 200, "the look counts for shop");
        assert_eq!(s.project_total("web").unwrap(), 0);
        assert_eq!(s.blocks(0, 1000).unwrap().len(), 1, "no block for the look");
    }

    #[test]
    fn a_real_switch_starts_where_the_focus_moved() {
        let (mut t, mut s) = (Tracker::new(300, 5).with_min_switch(10), Store::in_memory().unwrap());
        run(&mut t, &mut s, 0, 200, |now| if now < 100 { work("shop") } else { work("web") });
        assert_eq!(s.project_total("shop").unwrap(), 100);
        assert_eq!(s.project_total("web").unwrap(), 100);
        let b = s.blocks(0, 1000).unwrap();
        assert_eq!((b[1].project.as_str(), b[1].start), ("web", 100));
    }

    #[test]
    fn switching_back_and_forth_keeps_each_session() {
        let (mut t, mut s) = (Tracker::new(300, 5).with_min_switch(10), Store::in_memory().unwrap());
        let start = 1_800_000_000 - 1_800_000_000 % 86_400 + 43_200; // around midday
        run(&mut t, &mut s, start, start + 600, |now| {
            let n = now - start;
            if n < 200 || (300..400).contains(&n) || n >= 500 { work("shop") } else { work("web") }
        });
        assert_eq!(s.project_total("shop").unwrap() + s.project_total("web").unwrap(), 600, "nothing twice");
        let b = s.blocks(0, i64::MAX / 2).unwrap();
        let shop: Vec<_> = b.iter().filter(|b| b.project == "shop").map(|b| b.session.clone()).collect();
        let web: Vec<_> = b.iter().filter(|b| b.project == "web").map(|b| b.session.clone()).collect();
        assert_eq!((shop.len(), web.len()), (3, 2));
        assert!(shop.iter().all(|x| *x == shop[0]) && web.iter().all(|x| *x == web[0]));
        assert_ne!(shop[0], web[0]);
    }

    #[test]
    fn suspend_gap_is_not_counted() {
        let (mut t, mut s) = (Tracker::new(300, 5), Store::in_memory().unwrap());
        run(&mut t, &mut s, 0, 100, |_| work("shop"));
        // The laptop sleeps for an hour; input happened right after waking.
        run(&mut t, &mut s, 3700, 3800, |_| work("shop"));
        assert_eq!(s.project_total("shop").unwrap(), 200);
    }
}
