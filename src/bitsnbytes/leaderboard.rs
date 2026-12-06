use crate::bitsnbytes::meetup::get_overview_range;
use crate::{AppContext, AppError};
use anyhow::Context as _;
use poise::{ChoiceParameter, CreateReply};
use serenity::all::CreateEmbed;

// fixme?: if there were to theoretically be 25+ fams, discord rejects embeds > len(4096)
// in that case, would probably want to add pagination but im too lazy rn
// that fam estimate may change if we change score values too

// correspond to column letter; i.e. 0 = A, 1 = B
const COL_FAM_NAME: usize = 0;
const COL_TOTAL: usize = 1;
const COL_HANGOUT: usize = 2;
const COL_JOINT: usize = 3;
const COL_OFFICIAL: usize = 4;
const COL_MISC: usize = 5;

struct FamPoints {
    name: String,
    total: i64,
    hangout: i64,
    joint: i64,
    official: i64,
    misc: i64,
}

#[derive(ChoiceParameter, PartialEq, Eq, Copy, Clone, Debug)]
enum LeaderboardBy {
    #[name = "Total points"]
    Total,
    #[name = "Hangout points"]
    Hangout,
    #[name = "Joint points"]
    Joint,
    #[name = "Official B&B points"]
    Official,
    #[name = "Misc points"]
    Misc,
}

impl LeaderboardBy {
    fn key(self, fam: &FamPoints) -> i64 {
        match self {
            LeaderboardBy::Total => fam.total,
            LeaderboardBy::Hangout => fam.hangout,
            LeaderboardBy::Joint => fam.joint,
            LeaderboardBy::Official => fam.official,
            LeaderboardBy::Misc => fam.misc,
        }
    }
}

fn cell(row: &[String], idx: usize) -> i64 {
    row.get(idx)
        .and_then(|s| s.trim().parse::<i64>().ok())
        .unwrap_or(0)
}

fn format_stat(sorted_by: LeaderboardBy, kind: LeaderboardBy, n: i64, label: &str) -> String {
    if sorted_by == kind {
        format!("**{n} {label}**")
    } else {
        format!("{n} {label}")
    }
}

fn sort_fams(fams: &mut [FamPoints], by: LeaderboardBy) {
    fams.sort_by(|a, b| {
        by.key(b)
            .cmp(&by.key(a))
            .then(b.total.cmp(&a.total))
            .then_with(|| a.name.cmp(&b.name))
    });
}

/// Show the Bits & Bytes fam leaderboard by point types
#[poise::command(slash_command, guild_only)]
pub(crate) async fn leaderboard(
    ctx: AppContext<'_>,
    #[description = "What to sort by (default: total points)"] by: Option<LeaderboardBy>,
) -> Result<(), AppError> {
    ctx.defer_ephemeral().await?;
    let by = by.unwrap_or(LeaderboardBy::Total);

    let range = get_overview_range(ctx.data())
        .await
        .context("fetch B&B scores from sheet")?;

    let mut fams: Vec<FamPoints> = range
        .values
        .iter()
        .filter(|row| row.first().is_some_and(|name| !name.trim().is_empty()))
        .map(|row| FamPoints {
            name: row[COL_FAM_NAME].trim().to_owned(),
            total: cell(row, COL_TOTAL),
            hangout: cell(row, COL_HANGOUT),
            joint: cell(row, COL_JOINT),
            official: cell(row, COL_OFFICIAL),
            misc: cell(row, COL_MISC),
        })
        .collect();
    sort_fams(&mut fams, by);

    let mut scores: String = String::new();
    for (i, fam) in fams.iter().enumerate() {
        let line = format!(
            "{}. **__{}__**: {} ({}, {}, {}, {})\n",
            i + 1,
            fam.name,
            format_stat(by, LeaderboardBy::Total, fam.total, "pts"),
            format_stat(by, LeaderboardBy::Hangout, fam.hangout, "Hangouts"),
            format_stat(by, LeaderboardBy::Joint, fam.joint, "Joint Socials"),
            format_stat(
                by,
                LeaderboardBy::Official,
                fam.official,
                "Official Bits & Bytes Events"
            ),
            format_stat(by, LeaderboardBy::Misc, fam.misc, "Misc Points"),
        );
        scores.push_str(&line);
    }
    if scores.is_empty() {
        scores.push_str("No scores yet.");
    }

    let embed = CreateEmbed::new()
        .color(0xc0d9e5)
        .title("ICSSC Bits & Bytes Leaderboard")
        .thumbnail("https://studentcouncil.ics.uci.edu/assets/bits-and-bytes/become-a-byte.png")
        .description(
          format!("Fam hangouts are worth **1 point**, joint hangouts are worth **2 points**, and official B&B events are worth **5 points**.\n\n\
            {scores}\n\n\
            -# To sort the leaderboard by a certain type of point, provide a value to the optional `by` \
                parameter in `/bnb leaderboard by:type`\n\
            -# See more score info at https://icssc.link/bits-and-bytes-scores")
        );

    ctx.send(CreateReply::default().embed(embed).ephemeral(true))
        .await?;

    Ok(())
}
