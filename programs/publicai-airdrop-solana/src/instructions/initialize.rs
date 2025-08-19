use crate::errors::error::ErrorCode;
use crate::states::airdrop::*;
use crate::states::config::*;
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
    init,
    seeds = [Config::SEED_PREFIX],
    bump,
    payer = payer,
    space = 8 + Config::MAX_SIZE
    )]
    pub config: Box<Account<'info, Config>>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
    let config_state = &mut ctx.accounts.config;
    if config_state.initialized {
        return Err(ErrorCode::Initialized.into());
    }
    config_state.owner = *ctx.accounts.payer.key;
    config_state.initialized = true;
    Ok(())
}

#[derive(Accounts)]
pub struct IniClaim<'info> {
    #[account(
        init_if_needed,
        seeds = [State::SEED_PREFIX],
        bump,
        payer = payer,
        space = 8 + State::MAX_SIZE
    )]
    pub state: Box<Account<'info, State>>,

    pub mint: Account<'info, Mint>,

    #[account(
        constraint = token_vault.mint == mint.key() @ ErrorCode::InvalidTokenAccount,
        constraint = token_vault.owner == state.key() @ ErrorCode::InvalidVaultOwner,
    )]
    pub token_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"config".as_ref()],
        bump,
    )]
    pub config: Box<Account<'info, Config>>,
    #[account(
        mut,
        constraint = config.owner == payer.key() @ ErrorCode::OnlyOwner,
    )]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn ini_airdrop(ctx: Context<IniClaim>) -> Result<()> {
    let config_state = &mut ctx.accounts.config;
    if !config_state.initialized {
        return Err(ErrorCode::NotInitialized.into());
    }
    let state = &mut ctx.accounts.state;
    state.token_mint = ctx.accounts.mint.key();
    state.token_vault = ctx.accounts.token_vault.key();
    state.bump = ctx.bumps.state;
    Ok(())
}

#[derive(Accounts)]
pub struct UpdateMerkelRoot<'info> {
    #[account(
        mut,
        constraint = config.owner == payer.key() @ ErrorCode::OnlyOwner,
    )]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [State::SEED_PREFIX],
        bump,
    )]
    pub state: Box<Account<'info, State>>,

    #[account(
    mut,
    seeds = [Config::SEED_PREFIX],
    bump,
    )]
    pub config: Box<Account<'info, Config>>,

    pub system_program: Program<'info, System>,
}

pub fn update_merkel_root(ctx: Context<IniClaim>, root: [u8; 32]) -> Result<()> {
    let config_state = &mut ctx.accounts.config;
    if !config_state.initialized {
        return Err(ErrorCode::NotInitialized.into());
    }
    let state = &mut ctx.accounts.state;
    state.root = root;
    Ok(())
}
