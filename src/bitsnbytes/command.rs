use crate::bitsnbytes::leaderboard::leaderboard;
use crate::{AppContext, AppError};

#[poise::command(slash_command, subcommands("leaderboard"), guild_only)]
pub(crate) async fn bnb(ctx: AppContext<'_>) -> Result<(), AppError> {
    ctx.reply("base command is a noop").await?;
    Ok(())
}
