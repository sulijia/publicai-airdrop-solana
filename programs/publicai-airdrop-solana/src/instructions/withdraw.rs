use crate::errors::error::ErrorCode;
use crate::states::airdrop::State;
use crate::states::config::*;
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token;
use anchor_spl::token::{Mint, Token, TokenAccount, Transfer};

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        constraint = config.owner == payer.key() @ ErrorCode::OnlyOwner,
    )]
    pub payer: Signer<'info>,

    #[account(
    mut,
    seeds = [Config::SEED_PREFIX],
    bump,
    )]
    pub config: Box<Account<'info, Config>>,
    #[account(
        mut,
        seeds = [State::SEED_PREFIX],
        bump,
    )]
    pub state: Box<Account<'info, State>>,
    #[account(
        mut,
        constraint = token_vault.mint == state.token_mint @ ErrorCode::InvalidTokenAccount,
        constraint = token_vault.owner == state.key() @ ErrorCode::InvalidVaultOwner,
    )]
    pub token_vault: Box<Account<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = payer,
        associated_token::token_program = token_program,
        constraint = receiver.owner == payer.key() @ ErrorCode::InvalidTokenAccount,
        constraint = receiver.mint == state.token_mint @ ErrorCode::InvalidTokenAccount,
    )]
    pub receiver: Box<Account<'info, TokenAccount>>,
    pub mint: Box<Account<'info, Mint>>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let config_state = &mut ctx.accounts.config;
    if !config_state.initialized {
        return Err(ErrorCode::NotInitialized.into());
    }
    let state = &mut ctx.accounts.state;

    let seeds = &[b"state".as_ref(), &[state.bump]];
    let signer = &[&seeds[..]];
    // Transfer tokens
    let cpi_accounts = Transfer {
        from: ctx.accounts.token_vault.to_account_info(),
        to: ctx.accounts.receiver.to_account_info(),
        authority: ctx.accounts.state.to_account_info(),
    };

    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);

    token::transfer(cpi_ctx, amount)?;
    Ok(())
}
