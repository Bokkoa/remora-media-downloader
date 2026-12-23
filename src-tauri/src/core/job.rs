//! The download job and its state machine (data-model.md, `DownloadJob`).
//!
//! ```text
//! Starting -> Downloading -> Finishing -> Completed | CompletedWithFailures
//!    |             |  ^          |
//!    |             |  +----------+   (next playlist item)
//!    v             v              v
//!   Cancelling ---------------> Cancelled
//! Starting | Downloading | Finishing -> Failed
//! ```

use crate::core::error::CoreError;

/// Where a job is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobState {
    /// Folder created, tool not yet producing output.
    Starting,
    /// A tool is downloading an item.
    Downloading,
    /// An item is being finalized (tags, conversion, move).
    Finishing,
    /// Cancel accepted, cleanup running.
    Cancelling,
    /// Every item finished.
    Completed,
    /// A playlist finished with at least one failed item.
    CompletedWithFailures,
    /// Cancelled and cleaned up.
    Cancelled,
    /// Failed and cleaned up.
    Failed,
}

impl JobState {
    /// Every state, for exhaustive checks.
    pub const ALL: [Self; 8] = [
        Self::Starting,
        Self::Downloading,
        Self::Finishing,
        Self::Cancelling,
        Self::Completed,
        Self::CompletedWithFailures,
        Self::Cancelled,
        Self::Failed,
    ];

    /// True for states a job never leaves.
    pub fn is_final(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::CompletedWithFailures | Self::Cancelled | Self::Failed
        )
    }

    /// True when the state machine allows moving from `self` to `next`.
    pub fn can_move_to(self, next: Self) -> bool {
        use JobState::{
            Cancelled, Cancelling, Completed, CompletedWithFailures, Downloading, Failed,
            Finishing, Starting,
        };
        matches!(
            (self, next),
            (Starting, Downloading | Cancelling | Failed)
                | (Downloading, Finishing | Cancelling | Failed)
                | (
                    Finishing,
                    Downloading | Completed | CompletedWithFailures | Cancelling | Failed
                )
                | (Cancelling, Cancelled)
        )
    }
}

/// One download request being worked on. Only one is active at a time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadJob {
    id: String,
    state: JobState,
    stalled: bool,
    item_index: u32,
    item_count: u32,
}

impl DownloadJob {
    /// A new job in the `Starting` state.
    pub fn new(id: String, item_count: u32) -> Self {
        Self {
            id,
            state: JobState::Starting,
            stalled: false,
            item_index: 0,
            item_count,
        }
    }

    /// The job's identifier.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The current state.
    pub fn state(&self) -> JobState {
        self.state
    }

    /// True after 60 seconds without progress, until progress resumes or the job ends.
    pub fn is_stalled(&self) -> bool {
        self.stalled
    }

    /// Zero-based index of the item being worked on.
    pub fn item_index(&self) -> u32 {
        self.item_index
    }

    /// How many items the job has.
    pub fn item_count(&self) -> u32 {
        self.item_count
    }

    /// Moves to `next`, or fails if the state machine does not allow it.
    pub fn move_to(&mut self, next: JobState) -> Result<(), CoreError> {
        if !self.state.can_move_to(next) {
            return Err(CoreError::Internal {
                detail: format!("illegal job transition {:?} -> {:?}", self.state, next),
            });
        }
        // The next playlist item starts when finishing hands back to downloading.
        if self.state == JobState::Finishing && next == JobState::Downloading {
            self.item_index = self.item_index.saturating_add(1);
        }
        if next != JobState::Downloading {
            self.stalled = false;
        }
        self.state = next;
        Ok(())
    }

    /// Marks or clears the stalled flag. Only valid while `Downloading`.
    pub fn set_stalled(&mut self, stalled: bool) -> Result<(), CoreError> {
        if stalled && self.state != JobState::Downloading {
            return Err(CoreError::Internal {
                detail: format!("cannot stall a job in state {:?}", self.state),
            });
        }
        self.stalled = stalled;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use JobState::*;

    fn job() -> DownloadJob {
        DownloadJob::new("job-1".to_owned(), 1)
    }

    #[test]
    fn a_new_job_starts_in_starting_and_not_stalled() {
        let job = job();
        assert_eq!(job.state(), Starting);
        assert!(!job.is_stalled());
        assert_eq!(job.id(), "job-1");
        assert_eq!(job.item_count(), 1);
        assert_eq!(job.item_index(), 0);
    }

    #[test]
    fn final_states_are_exactly_the_four_end_states() {
        let finals: Vec<_> = JobState::ALL.into_iter().filter(|s| s.is_final()).collect();
        assert_eq!(
            finals,
            vec![Completed, CompletedWithFailures, Cancelled, Failed]
        );
    }

    #[test]
    fn a_final_state_is_never_left() {
        for from in JobState::ALL.into_iter().filter(|s| s.is_final()) {
            for to in JobState::ALL {
                assert!(!from.can_move_to(to), "{from:?} must not move to {to:?}");
            }
        }
    }

    #[test]
    fn the_allowed_transitions_are_exactly_the_documented_ones() {
        let allowed = [
            (Starting, Downloading),
            (Starting, Cancelling),
            (Starting, Failed),
            (Downloading, Finishing),
            (Downloading, Cancelling),
            (Downloading, Failed),
            (Finishing, Downloading),
            (Finishing, Completed),
            (Finishing, CompletedWithFailures),
            (Finishing, Cancelling),
            (Finishing, Failed),
            (Cancelling, Cancelled),
        ];
        for from in JobState::ALL {
            for to in JobState::ALL {
                assert_eq!(
                    from.can_move_to(to),
                    allowed.contains(&(from, to)),
                    "{from:?} -> {to:?}"
                );
            }
        }
    }

    #[test]
    fn a_single_item_job_can_run_to_completion() {
        let mut job = job();
        for next in [Downloading, Finishing, Completed] {
            job.move_to(next).expect("allowed transition");
        }
        assert_eq!(job.state(), Completed);
    }

    #[test]
    fn an_illegal_transition_is_refused_and_leaves_the_state_unchanged() {
        let mut job = job();
        let result = job.move_to(Completed);
        assert!(matches!(result, Err(CoreError::Internal { .. })));
        assert_eq!(job.state(), Starting);
    }

    #[test]
    fn a_finished_job_cannot_be_moved_again() {
        let mut job = job();
        job.move_to(Failed).expect("starting can fail");
        assert!(job.move_to(Downloading).is_err());
        assert_eq!(job.state(), Failed);
    }

    #[test]
    fn stalled_can_only_be_set_while_downloading() {
        let mut job = job();
        assert!(job.set_stalled(true).is_err());
        job.move_to(Downloading).expect("allowed");
        job.set_stalled(true).expect("downloading can stall");
        assert!(job.is_stalled());
    }

    #[test]
    fn leaving_downloading_clears_the_stalled_flag() {
        let mut job = job();
        job.move_to(Downloading).expect("allowed");
        job.set_stalled(true).expect("downloading can stall");
        job.move_to(Cancelling).expect("allowed");
        assert!(!job.is_stalled());
    }

    #[test]
    fn the_next_playlist_item_advances_the_item_index() {
        let mut job = DownloadJob::new("job-2".to_owned(), 3);
        job.move_to(Downloading).expect("allowed");
        job.move_to(Finishing).expect("allowed");
        job.move_to(Downloading).expect("next item");
        assert_eq!(job.item_index(), 1);
    }

    #[test]
    fn clearing_the_stalled_flag_is_allowed_when_not_downloading() {
        let mut job = job();
        assert!(job.set_stalled(false).is_ok());
    }
}
