//! Which requests for sound may continue each other's effect state.

use std::sync::atomic::{AtomicU64, Ordering};

use crate::SourceProvider;

/// One render of a project's sound from start to end: an export, Render Audio, a measurement of
/// the mix. The mixer and the clip effects keep their state (delay and reverb tails, compressor
/// envelopes) from block to block. Only requests of the same run continue it, so a render that
/// starts at the sample where playback or another render stopped does not take over its tails.
/// The state of a run goes with it.
///
/// A provider hands its run out with [`SourceProvider::audio_run`]. Providers without one share
/// their state, as playback needs: it takes a new provider for every edit made while it plays.
#[derive(Debug)]
pub struct AudioRun(u64);

/// Requests without a run of their own.
const SHARED: u64 = 0;

impl AudioRun {
    /// A run apart from every other.
    pub fn start() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(SHARED + 1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }

    /// What the caches of effect state tell the runs apart by.
    pub(crate) fn key(sources: &dyn SourceProvider) -> u64 {
        sources.audio_run().map_or(SHARED, |run| run.0)
    }
}

impl Drop for AudioRun {
    fn drop(&mut self) {
        crate::mixer::forget_run(self.0);
        crate::audio_fx::forget_run(self.0);
    }
}
