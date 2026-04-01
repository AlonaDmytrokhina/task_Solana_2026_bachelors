use anchor_lang::prelude::*;
use anchor_spl::{
    metadata::{
        create_metadata_accounts_v3, 
        CreateMetadataAccountsV3, 
        Metadata
    },
    token_2022::{self, MintTo, Token2022},
    token_interface::{Mint, TokenAccount},
};
use mpl_token_metadata::types::DataV2;

declare_id!("NFTitem111111111111111111111111111111111111");

#[program]
pub mod item_nft {
    use super::*;

    pub fn create_item_nft(
        ctx: Context<CreateItemNFT>, 
        name: String, 
        symbol: String, 
        uri: String
    ) -> Result<()> {
        let seeds = &[b"nft_authority".as_ref(), &[ctx.bumps.authority]];
        let signer = &[&seeds[..]];

        token_2022::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.player_token_account.to_account_info(),
                    authority: ctx.accounts.authority.to_account_info(),
                },
                signer,
            ),
            1,
        )?;

        let data_v2 = DataV2 {
            name,
            symbol,
            uri,
            seller_fee_basis_points: 0,
            creators: None,
            collection: None,
            uses: None,
        };

        let cpi_accounts = CreateMetadataAccountsV3 {
            metadata: ctx.accounts.metadata.to_account_info(),
            mint: ctx.accounts.mint.to_account_info(),
            mint_authority: ctx.accounts.authority.to_account_info(),
            payer: ctx.accounts.payer.to_account_info(),
            update_authority: ctx.accounts.authority.to_account_info(),
            system_program: ctx.accounts.system_program.to_account_info(),
            rent: ctx.accounts.rent.to_account_info(),
        };

        create_metadata_accounts_v3(
            CpiContext::new_with_signer(
                ctx.accounts.metadata_program.to_account_info(),
                cpi_accounts,
                signer,
            ),
            data_v2,
            true,
            true,
            None,
        )?;

        msg!("NFT успішно створено та додано метадані!");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateItemNFT<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(mut, seeds = [b"nft_authority"], bump)]
    pub authority: AccountInfo<'info>,

    #[account(
        init,
        payer = payer,
        mint::decimals = 0,
        mint::authority = authority,
        mint::freeze_authority = authority,
    )]
    pub mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub player_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub metadata: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token2022>,
    pub metadata_program: Program<'info, Metadata>,
    pub rent: Sysvar<'info, Rent>,
}