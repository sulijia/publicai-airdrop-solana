use anchor_lang::prelude::*;

#[account]
pub struct State {
    /// The mint address of the token to be distributed
    pub token_mint: Pubkey,

    /// The token vault that holds the tokens to be distributed
    pub token_vault: Pubkey,

    /// PDA bump seed
    pub bump: u8,

    /// Total claimed.
    pub claimed: u64,

    /// Merkel root.
    pub root: [u8; 32],

    /// Reserved space for future upgrades
    pub reserved: [u8; 64],
}

impl State {
    pub const SEED_PREFIX: &'static [u8; 5] = b"state";
    pub const MAX_SIZE: usize = 32 + // token_mint
        32 + // token_vault
        1 +  // bump
        8 + // claimed
        32 + // merkel root
        64; // reserved
}

#[account]
pub struct ClaimState {
    pub owner: Pubkey,
    pub reward: u64,
    pub claimed: bool,
}

impl ClaimState {
    pub const MAX_SIZE: usize = 32 + // owner
        8 + // reward
        1; // claimed
}
