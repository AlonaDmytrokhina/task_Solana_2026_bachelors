use anchor_lang::prelude::*;
use anchor_spl::token_2022::{self, Burn, Token2022};
use anchor_spl::token_interface::{Mint, TokenAccount};

declare_id!("Craft11111111111111111111111111111111111");

#[program]
pub mod crafting {
    use super::*;

    pub fn craft_saber(ctx: Context<CraftSaber>) -> Result<()> {
        let resources = [
            (&ctx.accounts.iron_ata, 3),
            (&ctx.accounts.wood_ata, 1),
            (&ctx.accounts.leather_ata, 1),
        ];

        for (ata, amount) in resources.iter() {
            token_2022::burn(
                CpiContext::new(
                    ctx.accounts.token_program.to_account_info(),
                    Burn {
                        mint: ata.mint.to_account_info(),
                        from: ata.to_account_info(),
                        authority: ctx.accounts.user.to_account_info(),
                    },
                ),
                *amount,
            )?;
        }

        msg!("Kossack Saber crafted!");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CraftSaber<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(mut)]
    pub iron_ata: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub wood_ata: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub leather_ata: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Program<'info, Token2022>,
}