use soroban_sdk::{contracttype, Address, Vec};

/// Represents the status of an Ajo/Esusu circle throughout its lifecycle
#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CircleStatus {
    Forming,   // Created, waiting for member collateral & full capacity
    Active,    // All members joined, cycle contributions underway
    Completed, // All cycles finished and all payouts distributed
    Defaulted, // A member defaulted and collateral could not cover deficit
    Terminated, // Circle emergency unwound; members can withdraw remaining collateral & unreleased funds
    Cancelled, // Circle cancelled before formation; all deposits refunded
}

/// Defines the recipient selection mechanism per cycle
#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayoutOrderMode {
    Fixed,      // Pre-determined order fixed at circle creation (MVP)
    Randomized, // Contract-generated pseudo-random order upon activation
    BidBased,   // Auction mechanism for priority queueing
}

/// Primary data structure representing a rotating savings circle
#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Circle {
    pub id: u64,
    pub creator: Address,
    pub token_address: Address,        // Stablecoin asset (e.g. USDC contract address)
    pub contribution_amount: i128,     // Fixed contribution per member per cycle
    pub interval: u64,                 // Cycle duration in seconds (ledger time)
    pub member_count: u32,             // Fixed total capacity
    pub payout_order_mode: PayoutOrderMode,
    pub collateral_required: i128,     // Required collateral per member
    pub current_cycle: u32,            // 0-indexed current cycle
    pub cycle_start_time: u64,         // Ledger timestamp when current cycle began
    pub status: CircleStatus,
    pub payout_schedule: Vec<Address>, // Ordered list of payout recipients
}

/// Member state within a specific circle
#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub address: Address,
    pub join_timestamp: u64,
    pub collateral_deposited: i128,
    pub has_received_payout: bool,
    pub reputation_score: u32,
}

/// Represents an auction bid submitted in BidBased (Chit fund) mode
#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bid {
    pub bidder: Address,
    pub discount_amount: i128,
    pub timestamp: u64,
}

/// Storage keys for contract persistent & instance data
#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataKey {
    CircleCount,
    Circle(u64),
    Member(u64, Address),
    CircleMembers(u64),
    CycleContributions(u64, u32), // (circle_id, cycle_index) -> Vec<Address> paid members
    CycleBids(u64, u32),          // (circle_id, cycle_index) -> Vec<Bid> submitted auction bids
    ContributionRefunded(u64, u32, Address), // (circle_id, cycle_index, member) -> bool claimed emergency refund
}

// TODO: DESIGN DECISION FOR USER
// 1. Grace period: Default 86400 seconds (24 hours). Adjust based on network/wallet friction requirements.
pub const DEFAULT_GRACE_PERIOD_SECONDS: u64 = 86_400;

/// Secondary delay after cycle deadline + grace period before a stalled Active circle
/// can be emergency-unwound (24 hours = 86,400 seconds), giving time for `handle_default` to slash defaulters first.
pub const EMERGENCY_UNWIND_DELAY_SECONDS: u64 = 86_400;

/// Grace window for circle formation before any member can trigger cancellation (7 days = 604,800 seconds)
pub const FORMING_EXPIRY_SECONDS: u64 = 7 * 86_400;

/// Minimum and maximum member count bounds for gas, CPU, and storage safety
pub const MIN_MEMBERS: u32 = 2;
pub const MAX_MEMBERS: u32 = 100;

// TODO: DESIGN DECISION FOR USER
// 2. Slashing penalty percentage: 100% of collateral is currently slashed to cover missing pot.
pub const DEFAULT_SLASHING_PERCENTAGE: u32 = 100;

/// Time-To-Live (TTL) rent management constants for persistent and instance storage
/// Threshold: 100,000 ledgers (when remaining TTL drops below this, extension is triggered)
/// Extend to: 200,000 ledgers (target ledger TTL to protect against state archival)
pub const TTL_THRESHOLD: u32 = 100_000;
pub const TTL_EXTEND_TO: u32 = 200_000;

