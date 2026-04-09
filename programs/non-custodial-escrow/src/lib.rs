use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Transfer, transfer, Token, TokenAccount};
declare_id!("2Yaw7wghyHE1JKB2BGHw5iAWfYaXGwBZqxxCJ1fiwqdZ");

#[program]
pub mod non_custodial_escrow {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, x_amount: u64, y_amount: u64) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow;
        escrow.bump = ctx.bumps.escrow;
        escrow.authority = ctx.accounts.seller.key();
        escrow.escrow_x_tokens = ctx.accounts.escrow_x_tokens.key();
        escrow.y_amount = y_amount;
        escrow.y_mint = ctx.accounts.y_mint.key();

        transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.seller_x_tokens.to_account_info(),
                    to: ctx.accounts.escrow_x_tokens.to_account_info(),
                    authority: ctx.accounts.seller.to_account_info(),
                },
            ),
            x_amount,
        )?;

        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct Escrow {
    authority: Pubkey,
    escrow_x_tokens: Pubkey,
    bump: u8,
    y_amount: u64,
    y_mint: Pubkey,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    seller: Signer<'info>,
    x_mint: Account<'info, Mint>,
    y_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = seller,
        space = 8 + Escrow::INIT_SPACE,
        seeds = [b"escrow", seller.key().as_ref()],
        bump
    )]
    pub escrow: Account<'info, Escrow>,

    #[account(
        init,
        payer = seller,
        token::mint = x_mint,
        token::authority = escrow,
    )]
    pub escrow_x_tokens: Account<'info, TokenAccount>,

    /// Seller's existing X token account to transfer from
    #[account(
        mut,
        constraint = seller_x_tokens.owner == seller.key(),
        constraint = seller_x_tokens.mint == x_mint.key(),
    )]
    pub seller_x_tokens: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}