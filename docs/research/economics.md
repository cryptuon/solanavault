# SolanaVault Economics

> **Updated December 2026:** The earlier VAULT token design has been withdrawn ([notice](https://docs.cryptuon.com/solanavault/architecture/tokenomics/)). Whether SolanaVault ever has a token is for the community to decide by consensus, once it is ready for mainnet. Any token would be earned through contribution or protocol work and never sold, with no team, advisor or investor allocation, and the maintainer bound by the same rules as every contributor. Cryptuon Research is community-driven, with no company or legal entity behind it; a DAO will be formed as the community grows. This is a historical research note; its token model (inflation, burns, block rewards to stakers) is withdrawn.

## Overview
The economics layer of SolanaVault implements a cryptoeconomic system that incentivizes reliable data storage and fast retrieval while ensuring network security through staking and slashing mechanisms.

## Economic Model

### Storage Providers
- **Staking**: Storage providers must stake tokens to participate in the network
- **Rewards**: Earn rewards for reliably storing and serving data
- **Slashing**: Risk losing staked tokens for failing to meet availability requirements
- **Minimum Stake**: Dynamic minimum based on network conditions and storage requirements

### Retrieval Miners
- **Fees**: Earn transaction fees for fast data retrieval
- **Competition**: Multiple miners can serve the same data, creating competition
- **Reputation**: Build reputation scores based on response times and reliability
- **Priority**: Higher reputation miners get priority for retrieval requests

### Token Model
Withdrawn (December 2026). There is no token; see the notice above.

## Staking Mechanism

### Staking Process
1. Providers lock tokens as collateral
2. Tokens are time-locked for a minimum period (e.g., 21 days)
3. Staked amount determines storage capacity allocation
4. Providers can add to their stake at any time

### Reward Distribution
- **Block Rewards**: Regular rewards distributed to active stakers
- **Retrieval Fees**: Percentage of retrieval fees go to storage providers
- **Performance Bonus**: Additional rewards for high-performance providers
- **Frequency**: Rewards distributed every epoch (e.g., 24 hours)

### Unstaking
- **Lock-up Period**: Staked tokens are locked for a minimum period
- **Withdrawal Delay**: After unstaking, tokens are available after a delay
- **Slashing Impact**: Slashed tokens cannot be withdrawn

## Slashing Mechanism

### Slashable Offenses
1. **Data Unavailability**: Failure to provide stored data when requested
2. **Incorrect Data**: Providing corrupted or incorrect data
3. **Downtime**: Extended periods of node unavailability
4. **Double Signing**: Attempting to sign conflicting data

### Slash Amounts
- **Minor Offenses**: 1-5% of staked tokens
- **Major Offenses**: 10-25% of staked tokens
- **Critical Offenses**: 50-100% of staked tokens

### Detection
- **Proof-of-Retrieval Challenges**: Random challenges to verify data availability
- **Reputation Monitoring**: Tracking provider performance metrics
- **Community Reporting**: Mechanism for reporting malicious behavior

## Retrieval Economics

### Pricing Model
- **Base Fee**: Fixed fee per retrieval request
- **Size Fee**: Additional fee based on data size
- **Priority Fee**: Optional fee for faster retrieval
- **Subscription**: Bulk pricing for high-volume users

### Competition Model
- **Multiple Providers**: Several nodes can store the same data
- **Retrieval Auction**: Clients can auction retrieval to fastest providers
- **Load Balancing**: Distribute retrieval requests across available nodes
- **Quality of Service**: Premium pricing for guaranteed response times

## Incentive Alignment

### Storage Incentives
- **Long-term Storage**: Higher rewards for longer data retention
- **Redundancy**: Rewards for maintaining multiple copies
- **Geographic Distribution**: Incentives for global data distribution
- **Freshness**: Rewards for keeping data up-to-date

### Retrieval Incentives
- **Speed Rewards**: Additional rewards for fast responses
- **Availability**: Rewards for consistent uptime
- **Bandwidth**: Compensation for bandwidth usage
- **Caching**: Incentives for proactive caching of popular data

## Economic Security

### Attack Resistance
- **Sybil Attack**: High staking requirements prevent cheap node creation
- **Eclipse Attack**: Geographic distribution requirements
- **Denial of Service**: Slashing for refusing valid retrieval requests
- **Data Corruption**: Slashing for providing incorrect data

### Game Theory
- **Nash Equilibrium**: System designed so honest behavior is optimal
- **Tragedy of Commons**: Mechanisms to prevent overuse of shared resources
- **Free Rider Problem**: Incentives for active participation rather than passive observation

## Implementation Details

### Smart Contracts
```rust
pub struct EconomicsEngine {
    staking_contract: StakingContract,
    slashing_contract: SlashingContract,
    reward_contract: RewardContract,
    retrieval_contract: RetrievalContract,
}

impl EconomicsEngine {
    pub fn stake_tokens(&mut self, provider: &ProviderId, amount: TokenAmount) -> Result<(), EconomicsError> {
        self.staking_contract.stake(provider, amount)
    }
    
    pub fn verify_and_reward(&mut self, provider: &ProviderId, challenge: &Challenge) -> Result<(), EconomicsError> {
        if self.verify_challenge(provider, challenge)? {
            self.reward_contract.distribute_reward(provider, RewardAmount::Base)
        } else {
            self.slashing_contract.slash(provider, SlashAmount::Minor)
        }
    }
}
```

### Parameters
- **Target Inflation Rate**: 2-5% annually
- **Slashing Thresholds**: Configurable based on offense severity
- **Reward Distribution**: Every 24 hours
- **Challenge Frequency**: Random, approximately every 1-24 hours per node

## Future Enhancements
- **Dynamic Pricing**: Algorithmic pricing based on network demand
- **Insurance Pool**: Community insurance against slashing events
- **Delegation**: Allow token holders to delegate stake to providers
- **Governance**: Token-based governance for economic parameter adjustments