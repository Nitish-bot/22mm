use anchor_lang::prelude::*;

declare_id!("FdBVXJ4m51pgh1xohS8xjqcZ4MH8h9RnSESwwn96J7zz");

#[program]
pub mod humpback {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
