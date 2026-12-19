//! # Reward Distribution
//!
//! Performance-based reward calculation and distribution system.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Reward distribution system for network participants
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewardDistribution {
    /// Rewards not yet distributed. Each epoch pays out of this pool.
    pub total_reward_pool: u64,
    /// Rewards distributed in the most recent epoch
    pub distributed_this_epoch: u64,
    /// Performance metrics by node
    pub performance_metrics: HashMap<String, PerformanceMetrics>,
    /// Reward history
    pub reward_history: Vec<RewardEpoch>,
}

/// Performance metrics for reward calculation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    /// Node ID
    pub node_id: String,
    /// Uptime percentage (0.0 to 1.0)
    pub uptime: f64,
    /// Average response time in milliseconds
    pub avg_response_time: u64,
    /// Data retrieval success rate (0.0 to 1.0)
    pub success_rate: f64,
    /// Storage proof verification rate (0.0 to 1.0)
    pub proof_success_rate: f64,
    /// Bandwidth contributed (bytes per second)
    pub bandwidth_contributed: u64,
    /// Storage space provided (bytes)
    pub storage_provided: u64,
}

/// Reward epoch record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewardEpoch {
    /// Epoch number
    pub epoch: u64,
    /// Timestamp
    pub timestamp: u64,
    /// Total rewards distributed
    pub total_distributed: u64,
    /// Rewards by node
    pub node_rewards: HashMap<String, u64>,
    /// Average performance score
    pub avg_performance_score: f64,
}

/// Reward calculation engine
pub struct RewardCalculator {
    /// Base reward rate (tokens per epoch per unit of stake)
    pub base_reward_rate: f64,
    /// Performance weight factors
    pub performance_weights: PerformanceWeights,
}

/// Weight factors for different performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceWeights {
    /// Weight for uptime (default: 0.3)
    pub uptime_weight: f64,
    /// Weight for response time (default: 0.2)
    pub response_time_weight: f64,
    /// Weight for success rate (default: 0.2)
    pub success_rate_weight: f64,
    /// Weight for storage proof (default: 0.15)
    pub proof_weight: f64,
    /// Weight for bandwidth contribution (default: 0.1)
    pub bandwidth_weight: f64,
    /// Weight for storage provision (default: 0.05)
    pub storage_weight: f64,
}

impl RewardDistribution {
    /// Create a new reward distribution system
    pub fn new() -> Self {
        Self {
            total_reward_pool: 0,
            distributed_this_epoch: 0,
            performance_metrics: HashMap::new(),
            reward_history: Vec::new(),
        }
    }

    /// Update performance metrics for a node
    pub fn update_performance_metrics(
        &mut self,
        node_id: String,
        metrics: PerformanceMetrics,
    ) {
        self.performance_metrics.insert(node_id, metrics);
    }

    /// Add rewards to the pool
    pub fn add_to_reward_pool(&mut self, amount: u64) {
        self.total_reward_pool += amount;
    }

    /// Distribute the reward pool for the current epoch.
    ///
    /// Each node with metrics and a stake gets a share proportional to
    /// `performance_score * stake`. Shares are rounded down, the total never
    /// exceeds the pool, and what is paid out is removed from the pool, so the
    /// next epoch distributes only what is left plus anything added since.
    pub fn distribute_epoch_rewards(
        &mut self,
        calculator: &RewardCalculator,
        staked_amounts: &HashMap<String, u64>,
    ) -> Result<HashMap<String, u64>, RewardError> {
        let mut epoch_rewards = HashMap::new();

        // Weight of each eligible node: performance score times stake
        let mut weights = Vec::new();
        let mut total_weight = 0.0;
        let mut total_performance_score = 0.0;

        for (node_id, metrics) in &self.performance_metrics {
            if let Some(&staked_amount) = staked_amounts.get(node_id) {
                let performance_score = calculator.calculate_performance_score(metrics);
                let weight = performance_score * staked_amount as f64;
                total_weight += weight;
                total_performance_score += performance_score;
                weights.push((node_id.clone(), weight));
            }
        }

        if weights.is_empty() || total_weight <= 0.0 {
            return Err(RewardError::NoEligibleNodes);
        }

        let available_rewards = self.total_reward_pool;
        let mut remaining = available_rewards;

        for (node_id, weight) in &weights {
            let share = weight / total_weight;
            // Rounded down, and capped so floating-point rounding can never
            // pay out more than the pool holds.
            let node_reward = ((available_rewards as f64 * share) as u64).min(remaining);
            remaining -= node_reward;
            epoch_rewards.insert(node_id.clone(), node_reward);
        }

        // Record the epoch
        let epoch_num = self.reward_history.len() as u64 + 1;
        let total_distributed = available_rewards - remaining;

        let reward_epoch = RewardEpoch {
            epoch: epoch_num,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            total_distributed,
            node_rewards: epoch_rewards.clone(),
            avg_performance_score: total_performance_score / weights.len() as f64,
        };

        self.reward_history.push(reward_epoch);
        self.total_reward_pool -= total_distributed;
        self.distributed_this_epoch = total_distributed;

        Ok(epoch_rewards)
    }

    /// Get reward statistics
    pub fn get_reward_stats(&self) -> RewardStats {
        RewardStats {
            total_reward_pool: self.total_reward_pool,
            distributed_this_epoch: self.distributed_this_epoch,
            total_nodes: self.performance_metrics.len(),
            epochs_completed: self.reward_history.len(),
            avg_rewards_per_epoch: if self.reward_history.is_empty() {
                0
            } else {
                self.reward_history.iter()
                    .map(|e| e.total_distributed)
                    .sum::<u64>() / self.reward_history.len() as u64
            },
        }
    }
}

impl RewardCalculator {
    /// Create a new reward calculator with default weights
    pub fn new() -> Self {
        Self {
            base_reward_rate: 0.1, // 10% base reward rate
            performance_weights: PerformanceWeights::default(),
        }
    }

    /// Calculate performance score for a node based on metrics
    pub fn calculate_performance_score(&self, metrics: &PerformanceMetrics) -> f64 {
        let weights = &self.performance_weights;

        // Normalize response time (lower is better, so invert)
        let response_time_score = if metrics.avg_response_time > 0 {
            1000.0 / (metrics.avg_response_time as f64).max(100.0)
        } else {
            1.0
        };

        // Calculate weighted performance score
        let score = metrics.uptime * weights.uptime_weight
            + response_time_score * weights.response_time_weight
            + metrics.success_rate * weights.success_rate_weight
            + metrics.proof_success_rate * weights.proof_weight
            + (metrics.bandwidth_contributed as f64 / 1_000_000.0).min(1.0) * weights.bandwidth_weight
            + (metrics.storage_provided as f64 / 1_000_000_000.0).min(1.0) * weights.storage_weight;

        score.max(0.0).min(2.0) // Cap between 0 and 2
    }
}

impl Default for PerformanceWeights {
    fn default() -> Self {
        Self {
            uptime_weight: 0.3,
            response_time_weight: 0.2,
            success_rate_weight: 0.2,
            proof_weight: 0.15,
            bandwidth_weight: 0.1,
            storage_weight: 0.05,
        }
    }
}

impl Default for RewardCalculator {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for RewardDistribution {
    fn default() -> Self {
        Self::new()
    }
}

/// Reward system statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewardStats {
    pub total_reward_pool: u64,
    pub distributed_this_epoch: u64,
    pub total_nodes: usize,
    pub epochs_completed: usize,
    pub avg_rewards_per_epoch: u64,
}

/// Reward system errors
#[derive(Debug, thiserror::Error)]
pub enum RewardError {
    #[error("No eligible nodes for reward distribution")]
    NoEligibleNodes,

    #[error("Insufficient reward pool")]
    InsufficientRewards,

    #[error("Invalid performance metrics")]
    InvalidMetrics,

    #[error("Reward calculation failed: {0}")]
    CalculationFailed(String),
}
#[cfg(test)]
mod tests {
    use super::*;

    /// Metrics with uptime, success and proof rates set to `rate` and the
    /// other inputs at their maximum (score 1.0 when `rate` is 1.0).
    fn metrics(node_id: &str, rate: f64) -> PerformanceMetrics {
        PerformanceMetrics {
            node_id: node_id.to_string(),
            uptime: rate,
            avg_response_time: 1_000,
            success_rate: rate,
            proof_success_rate: rate,
            bandwidth_contributed: 1_000_000,
            storage_provided: 1_000_000_000,
        }
    }

    fn setup(nodes: &[(&str, f64)], pool: u64) -> RewardDistribution {
        let mut distribution = RewardDistribution::new();
        for (node_id, rate) in nodes {
            distribution.update_performance_metrics(node_id.to_string(), metrics(node_id, *rate));
        }
        distribution.add_to_reward_pool(pool);
        distribution
    }

    fn stakes(entries: &[(&str, u64)]) -> HashMap<String, u64> {
        entries.iter().map(|(id, amount)| (id.to_string(), *amount)).collect()
    }

    #[test]
    fn single_node_gets_the_pool_not_a_multiple_of_its_stake() {
        let calculator = RewardCalculator::new();
        let mut distribution = setup(&[("a", 1.0)], 10_000);

        let rewards = distribution
            .distribute_epoch_rewards(&calculator, &stakes(&[("a", 1_000)]))
            .unwrap();

        assert_eq!(rewards["a"], 10_000);
        assert_eq!(distribution.total_reward_pool, 0);
        assert_eq!(distribution.distributed_this_epoch, 10_000);
    }

    #[test]
    fn shares_are_proportional_to_score_times_stake_and_never_exceed_the_pool() {
        let calculator = RewardCalculator::new();
        let cases: Vec<(Vec<(&str, f64)>, Vec<(&str, u64)>)> = vec![
            (vec![("a", 1.0)], vec![("a", 7_000)]),
            (vec![("a", 1.0), ("b", 1.0)], vec![("a", 1_000), ("b", 3_000)]),
            (
                vec![("a", 1.0), ("b", 0.5), ("c", 0.25)],
                vec![("a", 1_000), ("b", 2_000), ("c", 3_000)],
            ),
        ];

        for (nodes, staked) in cases {
            let pool = 1_000_003;
            let mut distribution = setup(&nodes, pool);
            let staked = stakes(&staked);

            let rewards = distribution.distribute_epoch_rewards(&calculator, &staked).unwrap();

            let total: u64 = rewards.values().sum();
            assert!(total <= pool, "{} nodes paid {} from a pool of {}", nodes.len(), total, pool);
            assert!(pool - total < nodes.len() as u64, "only rounding dust is left");

            let weight = |id: &str| {
                calculator.calculate_performance_score(&distribution.performance_metrics[id])
                    * staked[id] as f64
            };
            let total_weight: f64 = nodes.iter().map(|(id, _)| weight(id)).sum();
            for (id, _) in &nodes {
                let expected = pool as f64 * weight(id) / total_weight;
                assert!((rewards[*id] as f64 - expected).abs() <= 1.0, "node {}", id);
            }
        }
    }

    #[test]
    fn later_epochs_pay_what_is_left_in_the_pool() {
        let calculator = RewardCalculator::new();
        let staked = stakes(&[("a", 1_000), ("b", 1_000)]);
        let mut distribution = setup(&[("a", 1.0), ("b", 1.0)], 1_000);

        let first = distribution.distribute_epoch_rewards(&calculator, &staked).unwrap();
        assert_eq!(first.values().sum::<u64>(), 1_000);
        assert_eq!(distribution.total_reward_pool, 0);

        distribution.add_to_reward_pool(500);
        let second = distribution.distribute_epoch_rewards(&calculator, &staked).unwrap();
        assert_eq!(second.values().sum::<u64>(), 500);
        assert_eq!(distribution.distributed_this_epoch, 500);
        assert_eq!(distribution.reward_history.len(), 2);
    }

    #[test]
    fn nodes_without_stake_or_metrics_are_not_paid() {
        let calculator = RewardCalculator::new();
        let mut distribution = setup(&[("a", 1.0), ("b", 1.0)], 1_000);

        let rewards = distribution
            .distribute_epoch_rewards(&calculator, &stakes(&[("a", 1_000), ("unknown", 5_000)]))
            .unwrap();

        assert_eq!(rewards.len(), 1);
        assert_eq!(rewards["a"], 1_000);

        let mut empty = setup(&[("a", 1.0)], 1_000);
        assert!(matches!(
            empty.distribute_epoch_rewards(&calculator, &stakes(&[("unknown", 1_000)])),
            Err(RewardError::NoEligibleNodes)
        ));
    }
}
