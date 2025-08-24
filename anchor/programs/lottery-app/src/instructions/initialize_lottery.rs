use anchor_lang::prelude::*;

use anchor_spl::{
    metadata::{
        create_master_edition_v3, create_metadata_accounts_v3,
        mpl_token_metadata::types::{CollectionDetails, Creator, DataV2},
        sign_metadata, CreateMasterEditionV3, CreateMetadataAccountsV3, Metadata, SignMetadata,
    },
    token_interface::{mint_to, Mint, MintTo, TokenAccount, TokenInterface},
};

use crate::states::lottery::TokenLotteryConfig;

pub fn initialize_lottery(
    ctx: Context<InitializeLottery>,
    name: String,
    symbol: String,
    uri: String,
) -> Result<()> {
    // Create collection
    let seeds = [
        b"lottery_collection",
        &ctx.accounts.lottery_config.lottery_id.to_le_bytes()[..],
        ctx.accounts.signer.key.as_ref(),
        &[ctx.bumps.lottery_collection],
    ];
    let signer_seeds = [&seeds[..]];

    msg!("Create lottery collection...");

    let accounts = MintTo {
        authority: ctx.accounts.lottery_collection.to_account_info(),
        mint: ctx.accounts.lottery_collection.to_account_info(),
        to: ctx
            .accounts
            .lottery_collection_token_account
            .to_account_info(),
    };

    let cpi_context = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        accounts,
        &signer_seeds,
    );

    mint_to(cpi_context, 1)?;

    // Create metadata account
    let accounts = CreateMetadataAccountsV3 {
        metadata: ctx.accounts.lottery_collection_metadata.to_account_info(),
        mint: ctx.accounts.lottery_collection.to_account_info(),
        mint_authority: ctx.accounts.lottery_collection.to_account_info(),
        payer: ctx.accounts.signer.to_account_info(),
        update_authority: ctx.accounts.lottery_collection.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        rent: ctx.accounts.rent.to_account_info(),
    };

    let cpi_context = CpiContext::new_with_signer(
        ctx.accounts.token_metadata_program.to_account_info(),
        accounts,
        &signer_seeds,
    );

    msg!("Create metadata for collection...");

    create_metadata_accounts_v3(
        cpi_context,
        DataV2 {
            name,
            symbol,
            uri,
            seller_fee_basis_points: 0,
            creators: Some(vec![Creator {
                address: ctx.accounts.lottery_collection.key(),
                share: 100,
                verified: false,
            }]),
            collection: None,
            uses: None,
        },
        true,
        true,
        Some(CollectionDetails::V1 { size: 0 }),
    )?;

    // Create master edition
    msg!("Create master edition...");

    let accounts = CreateMasterEditionV3 {
        edition: ctx
            .accounts
            .lottery_collection_master_edition
            .to_account_info(),
        mint: ctx.accounts.lottery_collection.to_account_info(),
        update_authority: ctx.accounts.lottery_collection.to_account_info(),
        mint_authority: ctx.accounts.lottery_collection.to_account_info(),
        payer: ctx.accounts.signer.to_account_info(),
        metadata: ctx.accounts.lottery_collection_metadata.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        rent: ctx.accounts.rent.to_account_info(),
    };

    let cpi_context = CpiContext::new_with_signer(
        ctx.accounts.token_metadata_program.to_account_info(),
        accounts,
        &signer_seeds,
    );

    create_master_edition_v3(cpi_context, Some(0))?;

    // Verifying collection
    msg!("Verifying collection...");

    let accounts = SignMetadata {
        creator: ctx.accounts.lottery_collection.to_account_info(),
        metadata: ctx.accounts.lottery_collection_metadata.to_account_info(),
    };

    let cpi_context = CpiContext::new_with_signer(
        ctx.accounts.token_metadata_program.to_account_info(),
        accounts,
        &signer_seeds,
    );

    sign_metadata(cpi_context)?;

    Ok(())
}

#[derive(Accounts)]
pub struct InitializeLottery<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        seeds = [b"lottery", lottery_config.lottery_id.to_le_bytes().as_ref(), signer.key.as_ref()],
        bump
    )]
    pub lottery_config: Account<'info, TokenLotteryConfig>,

    #[account(
        init,
        payer = signer,
        mint::decimals = 0,
        mint::authority = lottery_collection,
        mint::freeze_authority = lottery_collection,
        mint::token_program = token_program,
        seeds = [b"lottery_collection", lottery_config.lottery_id.to_le_bytes().as_ref(), signer.key.as_ref()],
        bump
    )]
    pub lottery_collection: InterfaceAccount<'info, Mint>,

    #[account(
        init_if_needed,
        payer = signer,
        token::mint = lottery_collection,
        token::authority = lottery_collection_token_account,
        token::token_program = token_program,
        seeds = [b"lottery_collection_token_account", lottery_config.lottery_id.to_le_bytes().as_ref(), signer.key.as_ref()],
        bump
    )]
    pub lottery_collection_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"metadata", token_metadata_program.key().as_ref(), lottery_collection.key().as_ref()],
        bump,
        seeds::program = token_metadata_program.key()
    )]
    /// CHECK: This account is checked by metadata program.
    pub lottery_collection_metadata: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [b"metadata", token_metadata_program.key().as_ref(), lottery_collection.key().as_ref(), b"edition"],
        bump,
        seeds::program = token_metadata_program.key()
    )]
    /// CHECK: This account is checked by metadata program.
    pub lottery_collection_master_edition: UncheckedAccount<'info>,

    pub token_metadata_program: Program<'info, Metadata>,

    pub token_program: Interface<'info, TokenInterface>,

    pub system_program: Program<'info, System>,

    pub rent: Sysvar<'info, Rent>,
}
