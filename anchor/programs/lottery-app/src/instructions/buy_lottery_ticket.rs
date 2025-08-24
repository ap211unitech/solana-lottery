use anchor_lang::{prelude::*, system_program};

use anchor_spl::{
    associated_token::AssociatedToken,
    metadata::{
        create_master_edition_v3, create_metadata_accounts_v3, mpl_token_metadata::types::DataV2,
        set_and_verify_sized_collection_item, CreateMasterEditionV3, CreateMetadataAccountsV3,
        Metadata, SetAndVerifySizedCollectionItem,
    },
    token::{mint_to, MintTo},
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::{constants::TICKET_URI, errors::ErrorCode, states::lottery::TokenLotteryConfig};

pub fn buy_lottery_ticket(ctx: Context<BuyLotteryTicket>) -> Result<()> {
    let clock = Clock::get()?;

    // Check if lottery is open
    if clock.slot < ctx.accounts.lottery_config.start_time
        || clock.slot > ctx.accounts.lottery_config.end_time
    {
        return Err(ErrorCode::LotteryNotOpen.into());
    }

    // Pay ticket price
    msg!("Paying ticket price...");

    let cpi_context = CpiContext::new(
        ctx.accounts.system_program.to_account_info(),
        system_program::Transfer {
            from: ctx.accounts.signer.to_account_info(),
            to: ctx.accounts.lottery_config.to_account_info(),
        },
    );

    system_program::transfer(cpi_context, ctx.accounts.lottery_config.ticket_price)?;

    ctx.accounts.lottery_config.lottery_pot_amount += ctx.accounts.lottery_config.ticket_price;

    // Create ticket mint account
    msg!("Creating ticket mint...");

    let seeds = [
        b"lottery_collection",
        &ctx.accounts.lottery_config.lottery_id.to_le_bytes()[..],
        ctx.accounts.signer.key.as_ref(),
        &[ctx.bumps.lottery_collection],
    ];
    let signer_seeds = [&seeds[..]];

    let cpi_context = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        MintTo {
            authority: ctx.accounts.lottery_collection.to_account_info(),
            mint: ctx.accounts.ticket.to_account_info(),
            to: ctx.accounts.signer_ticket_ata.to_account_info(),
        },
        &signer_seeds,
    );

    mint_to(cpi_context, 1)?;

    msg!("Create metadata for ticket...");

    let cpi_context = CpiContext::new_with_signer(
        ctx.accounts.token_metadata_program.to_account_info(),
        CreateMetadataAccountsV3 {
            metadata: ctx.accounts.ticket_metadata.to_account_info(),
            mint: ctx.accounts.ticket.to_account_info(),
            mint_authority: ctx.accounts.lottery_collection.to_account_info(),
            payer: ctx.accounts.signer.to_account_info(),
            update_authority: ctx.accounts.lottery_collection.to_account_info(),
            system_program: ctx.accounts.system_program.to_account_info(),
            rent: ctx.accounts.rent.to_account_info(),
        },
        &signer_seeds,
    );

    create_metadata_accounts_v3(
        cpi_context,
        DataV2 {
            name: format!(
                "Lottery Ticket #{}",
                ctx.accounts.lottery_config.total_tickets
            ),
            symbol: "TICKET".into(),
            uri: TICKET_URI.into(),
            seller_fee_basis_points: 0,
            creators: None,
            collection: None,
            uses: None,
        },
        true,
        true,
        None,
    )?;

    // Create master edition
    msg!("Create master edition...");

    let accounts = CreateMasterEditionV3 {
        edition: ctx.accounts.ticket_master_edition.to_account_info(),
        mint: ctx.accounts.ticket.to_account_info(),
        update_authority: ctx.accounts.lottery_collection.to_account_info(),
        mint_authority: ctx.accounts.lottery_collection.to_account_info(),
        payer: ctx.accounts.signer.to_account_info(),
        metadata: ctx.accounts.ticket_metadata.to_account_info(),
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

    // Verify ticket as part of lottery collection
    msg!("Verify ticket as item of lottery collection...");

    let cpi_context = CpiContext::new_with_signer(
        ctx.accounts.token_metadata_program.to_account_info(),
        SetAndVerifySizedCollectionItem {
            metadata: ctx.accounts.ticket_metadata.to_account_info(),
            collection_authority: ctx.accounts.lottery_collection.to_account_info(),
            payer: ctx.accounts.signer.to_account_info(),
            update_authority: ctx.accounts.lottery_collection.to_account_info(),
            collection_mint: ctx.accounts.lottery_collection.to_account_info(),
            collection_metadata: ctx.accounts.lottery_collection_metadata.to_account_info(),
            collection_master_edition: ctx
                .accounts
                .lottery_collection_master_edition
                .to_account_info(),
        },
        &signer_seeds,
    );

    set_and_verify_sized_collection_item(cpi_context, None)?;

    ctx.accounts.lottery_config.total_tickets += 1;

    Ok(())
}

#[derive(Accounts)]
pub struct BuyLotteryTicket<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"lottery", lottery_config.lottery_id.to_le_bytes().as_ref(), signer.key.as_ref()],
        bump
    )]
    pub lottery_config: Account<'info, TokenLotteryConfig>,

    #[account(
        mint::decimals = 0,
        mint::authority = lottery_collection,
        mint::freeze_authority = lottery_collection,
        mint::token_program = token_program,
        seeds = [b"lottery_collection", lottery_config.lottery_id.to_le_bytes().as_ref(), signer.key.as_ref()],
        bump
    )]
    pub lottery_collection: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer = signer,
        mint::authority = lottery_collection,
        mint::freeze_authority = lottery_collection,
        mint::decimals = 0,
        mint::token_program = token_program,
        seeds = [b"ticket", lottery_config.total_tickets.to_le_bytes().as_ref(), lottery_collection.key().as_ref()],
        bump
    )]
    pub ticket: InterfaceAccount<'info, Mint>, // Create ticket NFT mint account (which will be issued to signer eventually)

    #[account(
        mut,
        seeds = [b"metadata", token_metadata_program.key().as_ref(), ticket.key().as_ref()],
        bump,
        seeds::program = token_metadata_program.key()
    )]
    /// CHECK: This account is checked by metadata program.
    pub ticket_metadata: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [b"metadata", token_metadata_program.key().as_ref(), ticket.key().as_ref(), b"edition"],
        bump,
        seeds::program = token_metadata_program.key()
    )]
    /// CHECK: This account is checked by metadata program.
    pub ticket_master_edition: UncheckedAccount<'info>,

    #[account(
        init_if_needed,
        payer = signer,
        associated_token::mint = ticket,
        associated_token::authority = signer,
        associated_token::token_program = token_program
    )]
    pub signer_ticket_ata: InterfaceAccount<'info, TokenAccount>,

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

    pub associated_token_program: Program<'info, AssociatedToken>,

    pub token_metadata_program: Program<'info, Metadata>,

    pub token_program: Interface<'info, TokenInterface>,

    pub system_program: Program<'info, System>,

    pub rent: Sysvar<'info, Rent>,
}
