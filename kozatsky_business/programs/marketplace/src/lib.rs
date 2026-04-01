use anchor_lang::prelude::*;
use anchor_spl::token_2022::{self, Burn, MintTo, Token2022};

declare_id!("Markt11111111111111111111111111111111111");

#[program]
pub mod marketplace {
    use super::*;

    pub fn sell_item(ctx: Context<SellItem>) -> Result<()> {
        token_2022::burn(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Burn {
                    mint: ctx.accounts.nft_mint.to_account_info(),
                    from: ctx.accounts.nft_ata.to_account_info(),
                    authority: ctx.accounts.seller.to_account_info(),
                },
            ),
            1,
        )?;

        let seeds = &[b"magic_auth".as_ref(), &[ctx.bumps.magic_authority]];
        token_2022::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.magic_mint.to_account_info(),
                    to: ctx.accounts.seller_magic_ata.to_account_info(),
                    authority: ctx.accounts.magic_authority.to_account_info(),
                },
                &[&seeds[..]],
            ),
            100,
        )
    }
}

#[derive(Accounts)]
pub struct SellItem<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,
    #[account(mut)]
    pub nft_mint: Box<InterfaceAccount<'info, anchor_spl::token_interface::Mint>>,
    #[account(mut)]
    pub nft_ata: InterfaceAccount<'info, anchor_spl::token_interface::TokenAccount>,
    #[account(mut)]
    pub magic_mint: Box<InterfaceAccount<'info, anchor_spl::token_interface::Mint>>,
    #[account(mut)]
    pub seller_magic_ata: InterfaceAccount<'info, anchor_spl::token_interface::TokenAccount>,
    #[account(seeds = [b"magic_auth"], bump)]
    pub magic_authority: SystemAccount<'info>,
    pub token_program: Program<'info, Token2022>,
}