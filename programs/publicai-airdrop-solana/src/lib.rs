use anchor_lang::prelude::*;
mod errors;
mod instructions;
mod states;
mod utils;
use instructions::initialize::*;

declare_id!("75nxotHuXodhLymDgLLXBSVG3P8FNxo8ZiG57uMefput");

#[program]
pub mod publicai_airdrop_solana {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize::initialize(ctx)
    }
}
