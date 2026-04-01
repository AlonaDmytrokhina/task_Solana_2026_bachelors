use anchor_lang::prelude::*;
use crate::interface::MintResource; 

declare_id!("Search11111111111111111111111111111111111");

#[program]
pub mod search {
    use super::*;

    pub fn initialize_player(ctx: Context<InitPlayer>) -> Result<()> {
        ctx.accounts.player.last_search = 0;
        ctx.accounts.player.owner = ctx.accounts.user.key();
        Ok(())
    }

    pub fn search_resources(ctx: Context<Search>) -> Result<()> {
        let clock = Clock::get()?;
        let player = &mut ctx.accounts.player;

        require!(
            clock.unix_timestamp - player.last_search >= 60,
            GameError::Cooldown
        );

        let slot = clock.slot;
        let amount = 3; 

        player.last_search = clock.unix_timestamp;
        msg!("Resources found at slot: {}", slot);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitPlayer<'info> {
    #[account(init, payer = user, space = 8 + 32 + 8, seeds = [b"player", user.key().as_ref()], bump)]
    pub player: Account<'info, Player>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Search<'info> {
    #[account(mut, has_one = owner)]
    pub player: Account<'info, Player>,
    pub owner: Signer<'info>,
}

#[account]
pub struct Player {
    pub owner: Pubkey,
    pub last_search: i64,
}

#[error_code]
pub enum GameError {
    #[msg("Зачекайте 60 секунд перед наступним пошуком")]
    Cooldown,
}