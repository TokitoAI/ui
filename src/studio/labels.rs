//! The words the studio parts invent: button text, accessible names,
//! announcements and validation messages.
//!
//! Every English string the library chooses on its own is a field of
//! [`StudioLabels`], and the accessible name uses the same string as the
//! visible text. Set one value for the whole UI with [`StudioLabels::set`]
//! (it is stored in the egui context, like the text direction). Text that
//! the host passes in (a title, a message, a file name) is never changed.
//!
//! A label that needs a value holds a placeholder in braces, such as
//! `{name}`, so a translation can put the value where its grammar wants it.
//!
//! ```
//! # use tokito_ui::studio::StudioLabels;
//! # egui::__run_test_ui(|ui| {
//! let mut labels = StudioLabels::default();
//! labels.send = "Envoyer".to_owned();
//! labels.remove_attachment = "Retirer {name}".to_owned();
//! StudioLabels::set(ui.ctx(), labels);
//! assert_eq!(StudioLabels::get(ui.ctx()).send, "Envoyer");
//! # });
//! ```
use std::sync::{Arc, OnceLock};

macro_rules! labels {
    ($($(#[$meta:meta])* $field:ident : $default:expr,)*) => {
        /// The English words of the studio parts, replaceable in one place.
        /// See the [module docs](self).
        #[derive(Clone, Debug, PartialEq, Eq)]
        #[non_exhaustive]
        pub struct StudioLabels {
            $($(#[$meta])* pub $field: String,)*
        }

        impl Default for StudioLabels {
            fn default() -> Self {
                Self { $($field: $default.to_owned(),)* }
            }
        }

        impl StudioLabels {
            /// Every label with the name of its field, for tests and tools.
            pub fn entries(&self) -> Vec<(&'static str, &str)> {
                vec![$((stringify!($field), self.$field.as_str()),)*]
            }

            /// The English defaults with each letter replaced by a Cyrillic
            /// one and the `{placeholders}` kept. Render with it and no
            /// English word of the library is left on screen or in the
            /// accessibility tree, so a missing override shows at once.
            pub fn pseudo_localized() -> Self {
                Self { $($field: pseudo($default),)* }
            }
        }
    };
}

fn pseudo(english: &str) -> String {
    let mut out = String::with_capacity(english.len() * 2);
    let mut in_placeholder = false;
    for c in english.chars() {
        match c {
            '{' => {
                in_placeholder = true;
                out.push(c);
            }
            '}' => {
                in_placeholder = false;
                out.push(c);
            }
            c if c.is_ascii_alphabetic() && !in_placeholder => {
                let n = u32::from(c.to_ascii_lowercase()) - u32::from('a');
                out.push(char::from_u32(0x0430 + n).unwrap_or(c));
            }
            c => out.push(c),
        }
    }
    out
}

labels! {
    // Chat messages.
    /// Name of a message from the reader.
    you: "You",
    /// Name of a message from the assistant.
    assistant: "Assistant",
    /// Name of a message with no author.
    message: "Message",
    /// Name of a group of messages.
    messages: "Messages",
    /// A reaction group. `{list}` is the host's reactions.
    reactions: "Reactions: {list}",
    /// A link that opens outside the app. `{name}` is the link's text.
    opens_in_new_tab: "{name} (opens in a new tab)",
    /// Shows the rest of a collapsed bubble.
    show_more: "Show more",
    /// Collapses an expanded bubble.
    show_less: "Show less",
    /// A thread row with unread messages. `{description}` is the row's text.
    unread: "{description}, unread",

    // Attachments.
    /// Name of a group of attachments.
    attachments: "Attachments",
    /// The state of an attachment that is uploading.
    uploading: "Uploading",
    /// The state of an attachment that is processing.
    processing: "Processing",
    /// The state of an attachment that failed.
    failed: "Failed",
    /// Name of an attachment's progress bar.
    upload_progress_name: "Upload progress",
    /// Upload progress. `{percent}` is a whole number.
    progress_percent: "{percent}%",
    /// Removes an attachment. `{name}` is its title.
    remove_attachment: "Remove {name}",
    /// The composer's attach button.
    attach_file: "Attach file",

    // Composer.
    /// Sends the draft.
    send: "Send",
    /// Stops the running reply.
    stop: "Stop",

    // Trace.
    /// A trace line's detail group. `{name}` is the line's name.
    trace_details: "{name} details",
    /// The description of a trace line that has not started.
    trace_pending: "Pending",

    // Scroller.
    /// Jumps to the newest message.
    jump_to_latest: "Jump to latest",

    // Questionnaire.
    /// The questionnaire's progress name.
    questionnaire_progress_name: "Questionnaire progress",
    /// Progress text. `{n}` is the current item, `{total}` the count.
    questionnaire_progress: "Question {n} of {total}",
    /// Shown when a required item has no answer.
    choose_to_continue: "Choose an answer to continue.",
    /// Shown when an optional item has no answer and was not skipped.
    answer_or_skip: "Answer, or skip this question, to continue.",
    /// Goes to the previous question.
    previous: "Previous",
    /// Goes to the next question.
    next: "Next",
    /// Submits the answers.
    submit: "Submit",
    /// Leaves an optional question empty.
    skip: "Skip",

    // Conversations.
    /// Title of the conversation list.
    conversations: "Conversations",
    /// Starts a conversation.
    new_conversation: "New conversation",
    /// Collapses the conversation sidebar.
    collapse_sidebar: "Collapse sidebar",
    /// Shows the collapsed conversation sidebar.
    show_conversations: "Show conversations",

    // AI helper rail.
    /// Name of the AI helper.
    ai_helper: "AI Helper",
    /// Opens the AI helper.
    open_ai_helper: "Open AI helper",
    /// Closes the AI helper.
    close_ai_helper: "Close AI helper",
    /// Collapses the AI helper.
    collapse_ai_helper: "Collapse AI helper",
    /// Welcome line of an empty AI helper.
    ai_helper_welcome: "Ask Tokito to modify your design instead of hunting through panels",
    /// Title of the suggestion chips.
    suggestions: "Suggestions",
    /// Placeholder of the AI helper's composer.
    ai_helper_composer_hint: "Ask Tokito to change something…",

    // Help and tools.
    /// The floating help button.
    help: "Help",
    /// A CAD tool button with no tooltip.
    tool: "Tool",

    // Suggestion card.
    /// Name of the suggestion card's list of changes.
    proposed_changes: "Proposed changes",
    /// Applies the chosen changes.
    apply_selected: "Apply selected",
    /// Applies the chosen changes. `{n}` are chosen, `{total}` are offered.
    apply_selected_count: "Apply selected ({n} of {total})",
    /// Discards every change.
    discard_all: "Discard all",
    /// Name of a change's checkbox. `{summary}` is the change.
    select_change: "Select {summary}",
    /// Description of a change that applied, after a partial apply.
    row_applied: "Applied",
    /// Description of a change that did not apply, after a partial apply.
    row_not_applied: "Not applied",
    /// Card status: waiting for the reader.
    status_pending: "Pending review",
    /// Card status: everything applied.
    status_applied: "Applied",
    /// Card status: some applied. `{n}` of `{total}`.
    status_applied_count: "Applied {n} of {total}",
    /// Card status badge: some applied. `{n}` of `{total}`.
    status_applied_fraction: "Applied {n}/{total}",
    /// Card status: the schematic changed under the suggestion.
    status_stale: "Stale: schematic changed",
    /// Card status: discarded.
    status_discarded: "Discarded",
    /// Card status: the host could not apply it.
    status_blocked: "Apply blocked",

    // Drag and drop.
    /// What a draggable item says about its keyboard path.
    drag_hint: "Press Space to pick up, then Tab to a drop target.",
    /// Announced on pick-up. `{name}` is the item.
    drag_grabbed: "Grabbed {name}. Press Tab to choose a drop target, Space to drop, Escape to cancel.",
    /// Announced when a drag is cancelled.
    drag_cancelled: "Cancelled",
    /// A drop target's description. `{name}` is the dragged item.
    drop_here: "Drop {name} here",
    /// Announced after a drop. `{name}` is the item, `{target}` the target.
    dropped_on: "Dropped {name} on {target}.",

    // Account and settings.
    /// Name of the verification code field.
    verification_code: "Verification code",
    /// Description of the code field. `{n}` is the length.
    code_length: "{n} digits",
    /// Name of the settings page and of its gear.
    settings: "Settings",
    /// The signed-out account button.
    sign_in: "Sign in",
    /// The signed-out account line.
    not_signed_in: "Not signed in",
    /// The line under it.
    sign_in_to_sync: "Sign in to sync",
    /// Heading for several organizations.
    organizations: "Organizations",
    /// Hint on an organization row while a switch to it is in flight.
    switching: "Switching…",
    /// Heading for one organization.
    organization: "Organization",
    /// Account menu entry that starts a new organization.
    create_organization: "Create organization",
    /// Account menu entry.
    account: "Account",
    /// Account menu entry.
    sign_out: "Sign out",
    /// A settings field that is saving.
    saving: "Saving",
    /// A settings field that saved.
    saved: "Saved",
    /// Name of a settings field with no placeholder.
    value: "Value",
    /// Placeholder of the notices filter.
    filter_notices: "Filter by crate or licence",
    /// Shown when the notices filter matches nothing.
    no_notices: "No notices match.",
    /// Name of the usage ring.
    usage: "Usage",
    /// Name of the credits button.
    credits: "Credits",
    /// Name of the credits button with a value. `{value}` is the host's text.
    credits_value: "Credits: {value}",
    /// Name of the header's project controls.
    project_controls: "Project controls",
    /// The header's back button.
    back: "Back",
    /// Name of the header's project name field.
    project_name: "Project name",
    /// Description of a save status that needs the reader's attention.
    needs_attention: "needs attention",
    /// Name of the save status when it has no text.
    save_status: "Save status",
    // The account menu's presence rows.
    /// Menu row that hides your cursor from teammates.
    hide_my_cursor: "Hide my cursor",
    /// Caption under the "Hide my cursor" row.
    hide_my_cursor_caption: "Others still see what you select.",
    /// Menu row that asks everyone in the design to follow you.
    ask_to_follow: "Ask everyone to follow me",
    // Presence and following.
    /// Accessible name of a presence avatar that says where the person is. `{name}` and `{where}` are filled by the widget.
    presence_member: "{name}, {where}",
    /// Accessible-name suffix of someone idle for a minute.
    presence_idle: "idle",
    /// Accessible-name suffix of someone away.
    presence_away: "away",
    /// Accessible-name suffix of someone in the middle of an edit.
    presence_editing: "editing",
    /// Accessible-name suffix of someone following you.
    presence_following_you: "following you",
    /// Accessible name of the presence stack.
    presence_group: "People in this design",
    /// First line of an avatar's tooltip. `{name}` and `{where}` are filled by the widget.
    presence_tooltip: "{name} · {where}",
    /// Second line of the tooltip of someone following you. `{name}` is filled by the widget.
    presence_follows_you: "{name} is following you",
    /// Accessible name of the "+N" disc of the presence stack. `{n}` is filled by the widget.
    presence_more: "{n} more",
    /// Heading and accessible name of the people list.
    presence_list: "People here",
    /// Menu item that moves the camera to a person; the name of their row in the people list. `{name}` is filled by the widget.
    presence_jump_to: "Jump to {name}",
    /// Menu item and eye button that follow a person. `{name}` is filled by the widget.
    presence_follow_name: "Follow {name}",
    /// Menu item and eye button while you follow a person. `{name}` is filled by the widget.
    presence_stop_following_name: "Stop following {name}",
    /// Note and tooltip for a person whose view is private. `{name}` is filled by the widget.
    presence_view_private: "{name}'s view is private",
    /// The people-list row for another device of yours. `{where}` is filled by the widget.
    presence_own_device: "You · {where}",
    /// Tooltip of the button that shows teammates' cursors again.
    presence_cursors_hidden: "Teammates' cursors hidden · Shift+C to show",
    /// Accessible name of the button that shows teammates' cursors again.
    presence_show_cursors: "Show teammates' cursors",
    // Following.
    /// Main text of the follow pill while you follow someone. `{name}` is filled by the widget.
    follow_following: "Following {name}",
    /// Muted hint in the follow pill, after the name.
    follow_esc: "Esc to stop",
    /// Accessible name of the pill's button that stops following.
    follow_stop: "Stop following",
    /// Main text of the pill shown right after you stop following. `{name}` is filled by the widget.
    follow_stopped: "Stopped following {name}",
    /// Link in the stopped pill that follows again.
    follow_again: "Follow again",
    /// Link in the stopped pill that returns to where you were.
    follow_back: "Back to where I was",
    /// Text of the pill shown when the person you followed disconnects. `{name}` is filled by the widget.
    follow_left: "{name} left",
    /// Text of the invite pill when someone asks everyone to follow. `{name}` is filled by the widget.
    follow_invite: "{name} wants to show you something",
    /// Button in the invite pill that accepts.
    follow_accept: "Follow",
    /// Button in the invite pill that declines.
    follow_decline: "Not now",
    // Version history.
    /// Description of a history row for the live version.
    history_mark_current: "Current version",
    /// Description of a history row for a safety point.
    history_mark_safety: "Safety point",
    /// Description of a history row for a named version.
    history_mark_named: "Named version",
    /// Description of a history row for a restore.
    history_mark_restore: "Restore",
    /// Description of a history row for a change that was not added.
    history_mark_not_added: "Not added",
    /// Name of the AI on a history row's mark.
    history_ai: "Tokito AI",
    /// Accessible name of the Compare-with-now key.
    compare_legend: "Compare key",
    /// Compare key: what exists now and did not then.
    compare_added: "Added since",
    /// Compare key: what changed.
    compare_changed: "Changed since",
    /// Compare key: what was there then and is gone now.
    compare_removed: "Removed since",
}

/// Fill the `{placeholders}` of a label in one left-to-right pass, so a value
/// that itself contains `{x}` is never expanded. An unknown `{x}` and a lone
/// `{` stay as written.
///
/// # Example
///
/// ```
/// use tokito_ui::studio::labels::fill;
///
/// assert_eq!(fill("Jump to {name}", &[("name", "Afnan")]), "Jump to Afnan");
/// // A value that contains `{x}` is not expanded.
/// assert_eq!(fill("Hi {name}", &[("name", "{x}"), ("x", "no")]), "Hi {x}");
/// ```
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let value = after.find('}').and_then(|close| {
            let key = &after[..close];
            values
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| (*v, close))
        });
        match value {
            Some((v, close)) => {
                out.push_str(v);
                rest = &after[close + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn default_labels() -> &'static Arc<StudioLabels> {
    static DEFAULT: OnceLock<Arc<StudioLabels>> = OnceLock::new();
    DEFAULT.get_or_init(|| Arc::new(StudioLabels::default()))
}

fn key() -> egui::Id {
    egui::Id::NULL.with("tokito_ui::studio::labels")
}

impl StudioLabels {
    /// Use these labels for every studio part drawn with `ctx`.
    pub fn set(ctx: &egui::Context, labels: StudioLabels) {
        ctx.data_mut(|d| d.insert_temp(key(), Arc::new(labels)));
    }

    /// The labels in force: the ones passed to [`StudioLabels::set`], or the
    /// English defaults.
    pub fn get(ctx: &egui::Context) -> Arc<StudioLabels> {
        ctx.data(|d| d.get_temp::<Arc<StudioLabels>>(key()))
            .unwrap_or_else(|| default_labels().clone())
    }
}

#[cfg(test)]
mod tests {
    use super::fill;

    #[test]
    fn fill_is_one_pass_so_values_are_never_expanded() {
        assert_eq!(
            fill("{name}, {where}", &[("name", "{where}"), ("where", "home")]),
            "{where}, home"
        );
        assert_eq!(fill("{x} {", &[("y", "1")]), "{x} {");
        assert_eq!(fill("{a}{b}", &[("a", "1"), ("b", "2")]), "12");
        assert_eq!(fill("no braces", &[]), "no braces");
        assert_eq!(fill("{a", &[("a", "1")]), "{a");
    }
}
