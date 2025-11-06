use anchor_lang::prelude::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS"); // این رو بعداً با کلید خودت عوض می‌کنیم

#[program]
pub mod solana_fee_insights {
    use super::*;

    pub fn request_analysis(ctx: Context<RequestAnalysis>, wallet: Pubkey) -> Result<()> {
        msg!("Analyzing wallet: {}", wallet);
        emit!(AnalysisRequested {
            requester: ctx.accounts.signer.key(),
            target_wallet: wallet,
            timestamp: Clock::get()?.unix_timestamp,
        });
        Ok(())
    }
}

#[derive(Accounts)]
pub struct RequestAnalysis<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
}

#[event]
pub struct AnalysisRequested {
    pub requester: Pubkey,
    pub target_wallet: Pubkey,
    pub timestamp: i64,
}