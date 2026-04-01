use anchor_lang::prelude::*;
use anchor_spl::token_2022::{self, MintTo, Token2022};
use anchor_spl::token_interface::{Mint, TokenAccount};

declare_id!("ResMgr11111111111111111111111111111111111");

#[program]
pub mod resource_manager {
    use super::*;

    pub fn mint_resource(ctx: Context<MintResource>, amount: u64) -> Result<()> {
        let seeds = &[b"resource_auth".as_ref(), &[ctx.bumps.authority]];
        let signer = &[&seeds[..]];

        token_2022::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.destination.to_account_info(),
                    authority: ctx.accounts.authority.to_account_info(),
                },
                signer,
            ),
            amount,
        )
    }
}

#[derive(Accounts)]
pub struct MintResource<'info> {
    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub destination: InterfaceAccount<'info, TokenAccount>,
    #[account(seeds = [b"resource_auth"], bump)]
    pub authority: SystemAccount<'info>,
    pub token_program: Program<'info, Token2022>,
}