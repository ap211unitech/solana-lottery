use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Lottery ticket sale is closed now")]
    LotteryNotOpen,
}
