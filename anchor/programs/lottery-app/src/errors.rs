use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Lottery ticket sale is closed now")]
    LotteryNotOpen,

    #[msg("Lottery not completed")]
    LotteryNotCompleted,

    #[msg("Not authorized")]
    NotAuthorized,

    #[msg("Randomness already revealed")]
    RandomnessAlreadyRevealed,

    #[msg("Incorrect randomness account")]
    IncorrectRandomnessAccount,

    #[msg("Winner not chosen")]
    WinnerNotChosen,

    #[msg("Winner already chosen")]
    WinnerChosen,

    #[msg("Randomness not resolved")]
    RandomnessNotResolved,

    #[msg("Ticket is not verified")]
    NotVerifiedTicket,

    #[msg("Incorrect ticket")]
    IncorrectTicket,
}
