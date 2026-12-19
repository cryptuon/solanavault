//! # Staking System
//!
//! Token staking and reward distribution for SolanaVault network participants.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Staking contract managing node participation and rewards
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StakingContract {
    /// Minimum stake required to participate
    pub minimum_stake: u64,
    /// Total staked tokens in the network
    pub total_staked: u64,
    /// Staked amounts by node ID
    pub stakes: HashMap<String, NodeStake>,
    /// Reward pool for distribution
    pub reward_pool: u64,
    /// Annual percentage yield for staking rewards
    pub base_apy: f64,
}

/// Staking information for a specific node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeStake {
    /// Node ID
    pub node_id: String,
    /// Amount of tokens staked
    pub staked_amount: u64,
    /// Timestamp when stake was created
    pub stake_timestamp: u64,
    /// Performance score affecting rewards
    pub performance_score: f64,
    /// Pending rewards to be claimed
    pub pending_rewards: u64,
    /// Total rewards earned
    pub total_rewards_earned: u64,
    /// Slashing record
    pub slashing_record: Vec<SlashingEvent>,
}

/// Record of slashing events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlashingEvent {
    /// Timestamp of slashing event
    pub timestamp: u64,
    /// Amount slashed
    pub amount: u64,
    /// Reason for slashing
    pub reason: SlashingReason,
    /// Severity of the offense
    pub severity: SlashingSeverity,
}

/// Reasons for slashing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SlashingReason {
    DataUnavailability,
    DataCorruption,
    ExtendedDowntime,
    FailedProofOfStorage,
    MaliciousBehavior,
}

/// Severity levels for slashing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SlashingSeverity {
    Minor,   // 5% slash
    Major,   // 15% slash
    Severe,  // 30% slash
    Critical, // 50% slash
}

/// Current Unix time in seconds, used by the wrappers that take no timestamp.
fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl StakingContract {
    /// Create a new staking contract
    pub fn new(minimum_stake: u64, base_apy: f64) -> Self {
        Self {
            minimum_stake,
            total_staked: 0,
            stakes: HashMap::new(),
            reward_pool: 0,
            base_apy,
        }
    }

    /// Stake tokens for a node, using the system clock
    pub fn stake_tokens(&mut self, node_id: String, amount: u64) -> Result<(), StakingError> {
        self.stake_tokens_at(node_id, amount, now_secs())
    }

    /// Stake tokens for a node at Unix time `now`.
    ///
    /// A new stake must meet the minimum. Staking again for a node that already
    /// has a stake adds to it: rewards accrued so far move to `pending_rewards`
    /// and the larger stake earns from `now`.
    pub fn stake_tokens_at(
        &mut self,
        node_id: String,
        amount: u64,
        now: u64,
    ) -> Result<(), StakingError> {
        let existing = self.stakes.contains_key(&node_id);
        if amount == 0 || (!existing && amount < self.minimum_stake) {
            return Err(StakingError::InsufficientStake);
        }

        let total_staked = self.total_staked.checked_add(amount)
            .ok_or_else(|| StakingError::StakingError("total stake overflows u64".to_string()))?;

        if existing {
            let accrued = self.calculate_pending_rewards_at(&node_id, now)?;
            let stake = self.stakes.get_mut(&node_id)
                .ok_or(StakingError::NodeNotFound)?;
            let staked_amount = stake.staked_amount.checked_add(amount)
                .ok_or_else(|| StakingError::StakingError("stake overflows u64".to_string()))?;
            stake.pending_rewards = stake.pending_rewards.saturating_add(accrued);
            stake.staked_amount = staked_amount;
            stake.stake_timestamp = now;
        } else {
            let node_stake = NodeStake {
                node_id: node_id.clone(),
                staked_amount: amount,
                stake_timestamp: now,
                performance_score: 1.0,
                pending_rewards: 0,
                total_rewards_earned: 0,
                slashing_record: Vec::new(),
            };
            self.stakes.insert(node_id, node_stake);
        }

        self.total_staked = total_staked;

        Ok(())
    }

    /// Unstake tokens for a node, using the system clock
    pub fn unstake_tokens(&mut self, node_id: &str, amount: u64) -> Result<u64, StakingError> {
        self.unstake_tokens_at(node_id, amount, now_secs())
    }

    /// Unstake tokens for a node at Unix time `now`.
    ///
    /// Rewards accrued so far move to `pending_rewards` and the remaining stake
    /// earns from `now`. When the whole stake is withdrawn the entry is removed
    /// and its pending rewards are returned; otherwise 0 is returned.
    pub fn unstake_tokens_at(
        &mut self,
        node_id: &str,
        amount: u64,
        now: u64,
    ) -> Result<u64, StakingError> {
        // Calculate pending rewards first (before borrowing mutably)
        let pending_rewards = self.calculate_pending_rewards_at(node_id, now)?;

        let stake = self.stakes.get_mut(node_id)
            .ok_or(StakingError::NodeNotFound)?;

        if amount > stake.staked_amount {
            return Err(StakingError::InsufficientStake);
        }

        // Add pending rewards before unstaking, and restart accrual from now
        stake.pending_rewards = stake.pending_rewards.saturating_add(pending_rewards);
        stake.stake_timestamp = now;

        stake.staked_amount -= amount;
        self.total_staked = self.total_staked.saturating_sub(amount);

        // Remove stake entry if no tokens left
        if stake.staked_amount == 0 {
            let final_stake = self.stakes.remove(node_id).unwrap();
            Ok(final_stake.pending_rewards)
        } else {
            Ok(0)
        }
    }

    /// Calculate pending rewards for a node, using the system clock
    pub fn calculate_pending_rewards(&self, node_id: &str) -> Result<u64, StakingError> {
        self.calculate_pending_rewards_at(node_id, now_secs())
    }

    /// Rewards accrued since the stake's timestamp up to Unix time `now`
    /// (0 if the clock is behind the timestamp). Does not include
    /// `pending_rewards`.
    pub fn calculate_pending_rewards_at(
        &self,
        node_id: &str,
        now: u64,
    ) -> Result<u64, StakingError> {
        let stake = self.stakes.get(node_id)
            .ok_or(StakingError::NodeNotFound)?;

        let staking_duration = now.saturating_sub(stake.stake_timestamp);
        let annual_rewards = (stake.staked_amount as f64 * self.base_apy) as u64;
        let time_factor = staking_duration as f64 / (365.25 * 24.0 * 3600.0); // Convert to years

        // Apply performance multiplier
        let performance_multiplier = stake.performance_score;
        let base_rewards = (annual_rewards as f64 * time_factor * performance_multiplier) as u64;

        Ok(base_rewards)
    }

    /// Update performance score for a node
    pub fn update_performance_score(&mut self, node_id: &str, score: f64) -> Result<(), StakingError> {
        let stake = self.stakes.get_mut(node_id)
            .ok_or(StakingError::NodeNotFound)?;

        // Performance score should be between 0.0 and 2.0 (200% for exceptional performance)
        stake.performance_score = score.max(0.0).min(2.0);
        Ok(())
    }

    /// Apply slashing to a node, using the system clock
    pub fn apply_slashing(
        &mut self,
        node_id: &str,
        reason: SlashingReason,
        severity: SlashingSeverity,
    ) -> Result<u64, StakingError> {
        self.apply_slashing_at(node_id, reason, severity, now_secs())
    }

    /// Apply slashing to a node, recording the event at Unix time `now`
    pub fn apply_slashing_at(
        &mut self,
        node_id: &str,
        reason: SlashingReason,
        severity: SlashingSeverity,
        now: u64,
    ) -> Result<u64, StakingError> {
        let stake = self.stakes.get_mut(node_id)
            .ok_or(StakingError::NodeNotFound)?;

        let slash_percentage = match severity {
            SlashingSeverity::Minor => 0.05,
            SlashingSeverity::Major => 0.15,
            SlashingSeverity::Severe => 0.30,
            SlashingSeverity::Critical => 0.50,
        };

        let slashed_amount = (stake.staked_amount as f64 * slash_percentage) as u64;

        // Record the slashing event
        let slashing_event = SlashingEvent {
            timestamp: now,
            amount: slashed_amount,
            reason,
            severity,
        };

        stake.slashing_record.push(slashing_event);
        stake.staked_amount = stake.staked_amount.saturating_sub(slashed_amount);
        self.total_staked = self.total_staked.saturating_sub(slashed_amount);

        Ok(slashed_amount)
    }

    /// Claim pending rewards, using the system clock
    pub fn claim_rewards(&mut self, node_id: &str) -> Result<u64, StakingError> {
        self.claim_rewards_at(node_id, now_secs())
    }

    /// Claim pending rewards at Unix time `now`; accrual restarts from `now`
    pub fn claim_rewards_at(&mut self, node_id: &str, now: u64) -> Result<u64, StakingError> {
        // Calculate pending rewards first (before borrowing mutably)
        let pending_rewards = self.calculate_pending_rewards_at(node_id, now)?;

        let stake = self.stakes.get_mut(node_id)
            .ok_or(StakingError::NodeNotFound)?;

        let total_claimable = stake.pending_rewards.saturating_add(pending_rewards);

        stake.pending_rewards = 0;
        stake.total_rewards_earned = stake.total_rewards_earned.saturating_add(total_claimable);

        // Reset reward calculation timestamp
        stake.stake_timestamp = now;

        Ok(total_claimable)
    }

    /// Get staking information for a node
    pub fn get_node_stake(&self, node_id: &str) -> Option<&NodeStake> {
        self.stakes.get(node_id)
    }

    /// Get network staking statistics
    pub fn get_staking_stats(&self) -> StakingStats {
        StakingStats {
            total_staked: self.total_staked,
            total_nodes: self.stakes.len(),
            minimum_stake: self.minimum_stake,
            base_apy: self.base_apy,
            reward_pool: self.reward_pool,
        }
    }

    /// Add tokens to the reward pool (typically from network fees)
    pub fn add_to_reward_pool(&mut self, amount: u64) {
        self.reward_pool += amount;
    }
}

/// Network staking statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StakingStats {
    pub total_staked: u64,
    pub total_nodes: usize,
    pub minimum_stake: u64,
    pub base_apy: f64,
    pub reward_pool: u64,
}

/// Staking system errors
#[derive(Debug, thiserror::Error)]
pub enum StakingError {
    #[error("Insufficient stake amount")]
    InsufficientStake,

    #[error("Node not found")]
    NodeNotFound,

    #[error("Invalid performance score")]
    InvalidPerformanceScore,

    #[error("Reward calculation failed")]
    RewardCalculationFailed,

    #[error("Staking error: {0}")]
    StakingError(String),
}
#[cfg(test)]
mod tests {
    use super::*;

    const YEAR: u64 = 31_557_600; // 365.25 days, as in calculate_pending_rewards_at
    const T0: u64 = 1_700_000_000;

    fn contract() -> StakingContract {
        StakingContract::new(100, 0.1) // 10% APY
    }

    #[test]
    fn staking_again_adds_to_the_stake_and_keeps_accrued_rewards() {
        let mut staking = contract();
        staking.stake_tokens_at("a".to_string(), 1_000, T0).unwrap();
        staking.stake_tokens_at("a".to_string(), 500, T0 + YEAR).unwrap();

        let stake = staking.get_node_stake("a").unwrap();
        assert_eq!(stake.staked_amount, 1_500);
        assert_eq!(stake.pending_rewards, 100); // a year on 1,000 at 10%
        assert_eq!(stake.stake_timestamp, T0 + YEAR);
        assert_eq!(staking.total_staked, 1_500);

        // A top-up may be below the minimum; a new stake may not.
        staking.stake_tokens_at("a".to_string(), 1, T0 + YEAR).unwrap();
        assert!(matches!(
            staking.stake_tokens_at("b".to_string(), 99, T0),
            Err(StakingError::InsufficientStake)
        ));
        assert!(matches!(
            staking.stake_tokens_at("a".to_string(), 0, T0),
            Err(StakingError::InsufficientStake)
        ));
        assert_eq!(staking.total_staked, 1_501);
    }

    #[test]
    fn partial_unstake_then_claim_does_not_count_a_period_twice() {
        let mut staking = contract();
        staking.stake_tokens_at("a".to_string(), 1_000, T0).unwrap();

        assert_eq!(staking.unstake_tokens_at("a", 500, T0 + YEAR).unwrap(), 0);
        assert_eq!(staking.total_staked, 500);

        // The year already moved to pending_rewards; nothing accrued since.
        assert_eq!(staking.claim_rewards_at("a", T0 + YEAR).unwrap(), 100);

        // The next year accrues on the remaining 500.
        assert_eq!(staking.claim_rewards_at("a", T0 + 2 * YEAR).unwrap(), 50);
        assert_eq!(staking.get_node_stake("a").unwrap().total_rewards_earned, 150);
    }

    #[test]
    fn unstaking_everything_returns_pending_rewards_and_removes_the_stake() {
        let mut staking = contract();
        staking.stake_tokens_at("a".to_string(), 1_000, T0).unwrap();

        assert_eq!(staking.unstake_tokens_at("a", 1_000, T0 + YEAR).unwrap(), 100);
        assert!(staking.get_node_stake("a").is_none());
        assert_eq!(staking.total_staked, 0);
    }

    #[test]
    fn slashing_reduces_the_stake_and_the_total() {
        let mut staking = contract();
        staking.stake_tokens_at("a".to_string(), 1_000, T0).unwrap();
        staking.stake_tokens_at("b".to_string(), 1_000, T0).unwrap();

        let slashed = staking
            .apply_slashing_at(
                "a",
                SlashingReason::ExtendedDowntime,
                SlashingSeverity::Major,
                T0 + 10,
            )
            .unwrap();

        assert_eq!(slashed, 150);
        let stake = staking.get_node_stake("a").unwrap();
        assert_eq!(stake.staked_amount, 850);
        assert_eq!(stake.slashing_record.len(), 1);
        assert_eq!(stake.slashing_record[0].timestamp, T0 + 10);
        assert_eq!(staking.total_staked, 1_850);
    }

    #[test]
    fn a_clock_behind_the_stake_timestamp_accrues_nothing() {
        let mut staking = contract();
        staking.stake_tokens_at("a".to_string(), 1_000, T0).unwrap();

        assert_eq!(staking.calculate_pending_rewards_at("a", T0 - 60).unwrap(), 0);
        assert_eq!(staking.claim_rewards_at("a", T0 - 60).unwrap(), 0);
    }

    #[test]
    fn unknown_nodes_are_reported() {
        let mut staking = contract();
        assert!(matches!(staking.unstake_tokens_at("x", 1, T0), Err(StakingError::NodeNotFound)));
        assert!(matches!(staking.claim_rewards_at("x", T0), Err(StakingError::NodeNotFound)));
        assert!(matches!(
            staking.calculate_pending_rewards_at("x", T0),
            Err(StakingError::NodeNotFound)
        ));
        assert!(matches!(
            staking.apply_slashing_at(
                "x",
                SlashingReason::DataCorruption,
                SlashingSeverity::Minor,
                T0,
            ),
            Err(StakingError::NodeNotFound)
        ));
        assert!(matches!(
            staking.update_performance_score("x", 1.0),
            Err(StakingError::NodeNotFound)
        ));
    }
}
