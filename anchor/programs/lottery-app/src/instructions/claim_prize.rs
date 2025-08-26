use anchor_lang::prelude::*;

use crate::{errors::ErrorCode, states::lottery::TokenLotteryConfig};
use anchor_spl::{
    metadata::{Metadata, MetadataAccount},
    token_interface::{Mint, TokenAccount, TokenInterface},
};

pub fn claim_prize(ctx: Context<ClaimPrize>) -> Result<()> {
    // Check if winner has been chosen
    require!(
        ctx.accounts.lottery_config.winner_chosen,
        ErrorCode::WinnerNotChosen
    );

    // Check if token is a part of the collection
    require!(
        ctx.accounts
            .ticket_metadata
            .collection
            .as_ref()
            .unwrap()
            .verified,
        ErrorCode::NotVerifiedTicket
    );
    require!(
        ctx.accounts
            .ticket_metadata
            .collection
            .as_ref()
            .unwrap()
            .key
            == ctx.accounts.lottery_collection.key(),
        ErrorCode::IncorrectTicket
    );

    let ticket_name = format!(
        "Lottery Ticket #{}",
        ctx.accounts.lottery_config.winner.unwrap_or(0)
    );
    let metadata_name = ctx.accounts.ticket_metadata.name.replace("\u{0}", "");

    msg!("Ticket name: {}", ticket_name);
    msg!("Metdata name: {}", metadata_name);

    // Check if the winner has the winning ticket
    require!(metadata_name == ticket_name, ErrorCode::IncorrectTicket);
    require!(
        ctx.accounts.signer_ticket_ata.amount > 0,
        ErrorCode::IncorrectTicket
    );

    **ctx
        .accounts
        .lottery_config
        .to_account_info()
        .lamports
        .borrow_mut() -= ctx.accounts.lottery_config.lottery_pot_amount;

    **ctx.accounts.signer.to_account_info().lamports.borrow_mut() +=
        ctx.accounts.lottery_config.lottery_pot_amount;

    ctx.accounts.lottery_config.lottery_pot_amount = 0;

    Ok(())
}

#[derive(Accounts)]
pub struct ClaimPrize<'info> {
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"lottery", lottery_config.lottery_id.to_le_bytes().as_ref(), signer.key.as_ref()],
        bump
    )]
    pub lottery_config: Account<'info, TokenLotteryConfig>,

    #[account(
        mint::decimals = 0,
        mint::token_program = token_program,
        seeds = [b"lottery_collection", lottery_config.lottery_id.to_le_bytes().as_ref(), signer.key.as_ref()],
        bump
    )]
    pub lottery_collection: InterfaceAccount<'info, Mint>,

    #[account(
        mint::authority = lottery_collection,
        mint::freeze_authority = lottery_collection,
        mint::decimals = 0,
        mint::token_program = token_program,
        seeds = [b"ticket", lottery_config.total_tickets.to_le_bytes().as_ref(), lottery_collection.key().as_ref()],
        bump
    )]
    pub ticket: InterfaceAccount<'info, Mint>,

    #[account(
        seeds = [b"metadata", token_metadata_program.key().as_ref(), ticket.key().as_ref()],
        bump,
        seeds::program = token_metadata_program.key()
    )]
    pub ticket_metadata: Account<'info, MetadataAccount>,

    #[account(
        associated_token::mint = ticket,
        associated_token::authority = signer,
        associated_token::token_program = token_program
    )]
    pub signer_ticket_ata: InterfaceAccount<'info, TokenAccount>,

    pub token_metadata_program: Program<'info, Metadata>,

    pub token_program: Interface<'info, TokenInterface>,
}
