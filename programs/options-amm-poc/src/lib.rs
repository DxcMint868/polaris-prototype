use anchor_lang::prelude::*;

declare_id!("HdC6LZCzYPrvj2yT23VneD49jN1mMffKHPDoy4EyMMbs");

#[program]
pub mod options_amm_poc {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
