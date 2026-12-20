/// The boost welcome messages. Each is a member-facing string, so the wording is
/// part of the bot's behaviour.
pub const BOOST_GREETINGS: [&str; 5] = [
    "🎉 Makasih udah ngeboost <@{user}>! Sekarang kamu bisa claim custom role pake `/booster-role claim` di sini.",
    "🔥 <@{user}> baru aja ngeboost! Langsung aja claim custom role kamu pake `/booster-role claim` di sini.",
    "✨ Thank you <@{user}> for the boost! Claim custom role kamu pake `/booster-role claim` di sini ya.",
    "👑 <@{user}> ngeboost server! Yuk langsung claim custom role pake `/booster-role claim` di sini.",
    "🎊 Ada booster baru nih, <@{user}>! Jangan lupa claim custom role kamu pake `/booster-role claim` di sini.",
];

/// Formats greeting `variant` for `user_id`; any integer is a valid variant.
pub fn greeting_for(variant: usize, user_id: &str) -> String {
    BOOST_GREETINGS[variant % BOOST_GREETINGS.len()].replace("{user}", user_id)
}

/// A member who gained the booster eligibility role gets a greeting; one who
/// lost it has their custom role removed. A member whose eligibility did not
/// change is left alone.
pub fn eligibility_changed(had_role: bool, has_role: bool) -> EligibilityChange {
    match (had_role, has_role) {
        (true, false) => EligibilityChange::Lost,
        (false, true) => EligibilityChange::Gained,
        _ => EligibilityChange::Unchanged,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EligibilityChange {
    Gained,
    Lost,
    Unchanged,
}
