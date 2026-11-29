use std::time::{Duration, Instant};

use crate::model::PlaybackStatus;

/// Drift threshold before re-anchoring to polled player timestamps.
pub const DEFAULT_RESYNC_THRESHOLD_MS: i64 = 350;

/// Smooth local playback clock anchored to sparse MPRIS2 position updates.
#[derive(Debug, Clone)]
pub struct PlaybackClock {
    anchor_elapsed_ms: u64,
    anchor_instant: Instant,
    rate: f64,
    nudge_ms: i64,
    resync_threshold_ms: i64,
    last_sampled_ms: Option<u64>,
}

impl Default for PlaybackClock {
    fn default() -> Self {
        Self::new(DEFAULT_RESYNC_THRESHOLD_MS)
    }
}

impl PlaybackClock {
    pub fn new(resync_threshold_ms: i64) -> Self {
        Self {
            anchor_elapsed_ms: 0,
            anchor_instant: Instant::now(),
            rate: 0.0,
            nudge_ms: 0,
            resync_threshold_ms,
            last_sampled_ms: None,
        }
    }

    /// Reset anchor and clear per-song nudge when switching tracks.
    pub fn reset_for_track(&mut self, elapsed_ms: u64, status: PlaybackStatus, now: Instant) {
        self.anchor_elapsed_ms = elapsed_ms;
        self.anchor_instant = now;
        self.rate = rate_for_status(status);
        self.nudge_ms = 0;
        self.last_sampled_ms = Some(elapsed_ms);
    }

    /// Update play/pause rate while preserving continuous position.
    pub fn set_status(&mut self, status: PlaybackStatus, now: Instant) {
        let current = self.raw_position_ms(now);
        self.anchor_elapsed_ms = current;
        self.anchor_instant = now;
        self.rate = rate_for_status(status);
    }

    /// Force an immediate re-anchor (for example after an MPRIS `Seeked` signal).
    pub fn seek_to(&mut self, position_ms: u64, now: Instant) {
        self.anchor_elapsed_ms = position_ms;
        self.anchor_instant = now;
        self.last_sampled_ms = Some(position_ms);
    }

    /// Apply a polled position only when the player actually reports a changed position
    /// that drifts beyond `resync_threshold_ms`, or when play/pause state changes.
    ///
    /// Some MPRIS2 players (such as `ytm-rs`) leave `Position` frozen while `Playing`;
    /// ignoring identical repeated samples lets the local clock keep advancing smoothly.
    pub fn sync_sample(&mut self, sampled_ms: u64, status: PlaybackStatus, now: Instant) -> bool {
        let next_rate = rate_for_status(status);
        let rate_changed = (next_rate - self.rate).abs() > f64::EPSILON;
        let sample_changed = self.last_sampled_ms != Some(sampled_ms);
        self.last_sampled_ms = Some(sampled_ms);

        if rate_changed {
            if sample_changed {
                self.anchor_elapsed_ms = sampled_ms;
            } else {
                self.anchor_elapsed_ms = self.raw_position_ms(now);
            }
            self.anchor_instant = now;
            self.rate = next_rate;
            return true;
        }

        if !sample_changed && next_rate > 0.0 {
            return false;
        }

        let projected = self.raw_position_ms(now) as i64;
        let drift = (sampled_ms as i64 - projected).abs();
        if drift > self.resync_threshold_ms {
            self.anchor_elapsed_ms = sampled_ms;
            self.anchor_instant = now;
            self.rate = next_rate;
            return true;
        }
        false
    }

    /// Shift lyrics earlier/later for the active track (`delta_ms` e.g. ±1000).
    pub fn nudge_by(&mut self, delta_ms: i64) -> i64 {
        self.nudge_ms = (self.nudge_ms + delta_ms).clamp(-10_000, 10_000);
        self.nudge_ms
    }

    pub fn set_nudge(&mut self, offset_ms: i64) -> i64 {
        self.nudge_ms = offset_ms.clamp(-10_000, 10_000);
        self.nudge_ms
    }

    pub fn reset_nudge(&mut self) {
        self.nudge_ms = 0;
    }

    pub fn nudge_ms(&self) -> i64 {
        self.nudge_ms
    }

    pub fn is_playing(&self) -> bool {
        self.rate > 0.0
    }

    /// Projected track playback position without lyric nudge.
    pub fn raw_position_ms(&self, now: Instant) -> u64 {
        if self.rate <= 0.0 || now <= self.anchor_instant {
            return self.anchor_elapsed_ms;
        }
        let delta: Duration = now.duration_since(self.anchor_instant);
        let advanced = (delta.as_secs_f64() * 1000.0 * self.rate).round() as u64;
        self.anchor_elapsed_ms.saturating_add(advanced)
    }

    /// Effective lyric lookup position including the per-track nudge offset.
    pub fn effective_position_ms(&self, now: Instant) -> u64 {
        self.raw_position_ms(now).saturating_add_signed(self.nudge_ms)
    }

    /// Convert a lyric cue to the player position where it should be displayed.
    pub fn player_position_for_lyric(&self, cue_ms: u64) -> u64 {
        cue_ms.saturating_add_signed(-self.nudge_ms)
    }
}

fn rate_for_status(status: PlaybackStatus) -> f64 {
    match status {
        PlaybackStatus::Playing => 1.0,
        PlaybackStatus::Paused | PlaybackStatus::Stopped => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_advances_and_ignores_small_drift() {
        let t0 = Instant::now();
        let mut clock = PlaybackClock::new(350);
        clock.reset_for_track(10_000, PlaybackStatus::Playing, t0);

        let t1 = t0 + Duration::from_millis(500);
        assert_eq!(clock.raw_position_ms(t1), 10_500);

        // Drift of 120ms is below 350ms threshold -> no re-anchor.
        assert!(!clock.sync_sample(10_620, PlaybackStatus::Playing, t1));
        assert_eq!(clock.raw_position_ms(t1), 10_500);

        // Drift of 600ms triggers re-anchor.
        assert!(clock.sync_sample(11_100, PlaybackStatus::Playing, t1));
        assert_eq!(clock.raw_position_ms(t1), 11_100);
    }

    #[test]
    fn clock_ignores_stale_frozen_position_while_playing() {
        let t0 = Instant::now();
        let mut clock = PlaybackClock::new(350);
        clock.reset_for_track(112_436, PlaybackStatus::Playing, t0);

        let t1 = t0 + Duration::from_millis(600);
        assert!(!clock.sync_sample(112_436, PlaybackStatus::Playing, t1));
        assert_eq!(clock.raw_position_ms(t1), 113_036);

        let t2 = t0 + Duration::from_millis(2_400);
        assert!(!clock.sync_sample(112_436, PlaybackStatus::Playing, t2));
        assert_eq!(clock.raw_position_ms(t2), 114_836);
    }

    #[test]
    fn clock_pauses_and_nudges_and_resets_on_new_track() {
        let t0 = Instant::now();
        let mut clock = PlaybackClock::default();
        clock.reset_for_track(5_000, PlaybackStatus::Playing, t0);
        clock.nudge_by(1_000);
        assert_eq!(clock.effective_position_ms(t0), 6_000);

        let t1 = t0 + Duration::from_millis(1_000);
        clock.set_status(PlaybackStatus::Paused, t1);
        let t2 = t1 + Duration::from_secs(5);
        assert_eq!(clock.raw_position_ms(t2), 6_000);
        assert_eq!(clock.effective_position_ms(t2), 7_000);

        clock.reset_for_track(0, PlaybackStatus::Playing, t2);
        assert_eq!(clock.nudge_ms(), 0);
        assert_eq!(clock.effective_position_ms(t2), 0);
    }

    #[test]
    fn lyric_seeks_reverse_the_offset_and_clamp_at_zero() {
        let mut clock = PlaybackClock::default();
        clock.set_nudge(1_000);
        assert_eq!(clock.player_position_for_lyric(3_500), 2_500);
        assert_eq!(clock.player_position_for_lyric(450), 0);
        clock.set_nudge(-750);
        assert_eq!(clock.player_position_for_lyric(3_500), 4_250);
    }
}
