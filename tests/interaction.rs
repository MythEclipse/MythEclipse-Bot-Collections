mod common;

use std::sync::Arc;

use app::discord::interaction::{AttachmentInput, InteractionOptions, InteractionRequest, handle_interaction};
use app::services::booster_role_service::{BoosterRoleService, RoleEdit, ServiceOptions};
use app::services::booster_role_store::BoosterRoleRecord;
use app::services::disclosure::DisclosureLinks;
use common::{FakeResponder, FakeRoleRepository, MemoryStore, ReplyCall::*};

const GUILD: &str = "guild-1";
const USER: &str = "user-1";
const NOW: i64 = 1_767_225_600_000;

fn disclosure() -> DisclosureLinks {
    DisclosureLinks {
        privacy_policy_url: "https://dcbot.asepharyana.my.id/apps/booster-role/privacy".to_owned(),
        terms_of_service_url: "https://dcbot.asepharyana.my.id/apps/booster-role/terms".to_owned(),
        contact_email: "superaseph@gmail.com".to_owned(),
        retention_days: 29,
    }
}

fn request(subcommand: &str) -> InteractionRequest {
    InteractionRequest {
        command_name: "booster-role".to_owned(),
        guild_id: Some(GUILD.to_owned()),
        user_id: USER.to_owned(),
        is_administrator: false,
        is_boosting: true,
        already_deferred: false,
        already_replied: false,
        options: InteractionOptions {
            subcommand: subcommand.to_owned(),
            ..Default::default()
        },
    }
}

fn record() -> BoosterRoleRecord {
    BoosterRoleRecord {
        guild_id: GUILD.to_owned(),
        user_id: USER.to_owned(),
        role_id: "role-1".to_owned(),
        name: "My Booster Role".to_owned(),
        color: Some("#AABBCC".to_owned()),
        color2: None,
        icon: None,
        created_at: NOW,
        updated_at: NOW,
    }
}

struct Harness {
    store: MemoryStore,
    repo: FakeRoleRepository,
    responder: FakeResponder,
}

impl Harness {
    fn new() -> Self {
        Self {
            store: MemoryStore::new(),
            repo: FakeRoleRepository::new(),
            responder: FakeResponder::new(),
        }
    }

    fn with_record(mut self) -> Self {
        self.store = MemoryStore::seed(vec![record()]);
        self
    }

    async fn run(&self, request: &InteractionRequest) {
        let service = BoosterRoleService::new(
            Arc::new(self.store.clone()),
            Arc::new(self.repo.clone()),
            ServiceOptions {
                anchor_position: 10,
                max_icon_bytes: 512_000,
                now_ms: Some(NOW),
            },
        );

        handle_interaction(request, &service, &disclosure(), &self.responder).await;
    }
}

#[tokio::test]
async fn claim_defers_then_creates_the_role_and_edits_the_reply() {
    let harness = Harness::new();
    let mut request = request("claim");
    request.options.name = Some("My Booster Role".to_owned());
    request.options.color = Some("#aabbcc".to_owned());

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Defer, EditReply("Booster role created: <@&role-1>".to_owned())]
    );
    assert_eq!(harness.repo.created()[0].color.as_deref(), Some("#AABBCC"));
}

#[tokio::test]
async fn claim_rejects_a_member_who_is_not_boosting() {
    let harness = Harness::new();
    let mut request = request("claim");
    request.is_boosting = false;
    request.options.name = Some("My Booster Role".to_owned());

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![
            Defer,
            EditReply("User must be currently boosting to claim a custom role".to_owned())
        ]
    );
}

#[tokio::test]
async fn claim_rejects_a_color_that_is_not_hex() {
    let harness = Harness::new();
    let mut request = request("claim");
    request.options.name = Some("My Booster Role".to_owned());
    request.options.color = Some("blue".to_owned());

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Defer, EditReply("Color must be a hex value like #AABBCC".to_owned())]
    );
}

#[tokio::test]
async fn claim_rejects_a_name_that_is_too_short() {
    let harness = Harness::new();
    let mut request = request("claim");
    request.options.name = Some("ab".to_owned());

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Defer, EditReply("Role name must be 3-32 characters".to_owned())]
    );
}

#[tokio::test]
async fn claim_requires_a_name() {
    let harness = Harness::new();

    harness.run(&request("claim")).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Defer, EditReply("name is required".to_owned())]
    );
}

#[tokio::test]
async fn rename_replies_with_the_success_message() {
    let harness = Harness::new().with_record();
    let mut request = request("rename");
    request.options.name = Some("New Name".to_owned());

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Reply {
            content: "Booster role renamed.".to_owned(),
            ephemeral: false
        }]
    );
}

#[tokio::test]
async fn recolor_replies_with_the_success_message() {
    let harness = Harness::new().with_record();
    let mut request = request("recolor");
    request.options.color = Some("#aabbcc".to_owned());
    request.options.color2 = Some("#ccddee".to_owned());

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Reply {
            content: "Booster role color updated.".to_owned(),
            ephemeral: false
        }]
    );
}

#[tokio::test]
async fn icon_defers_then_edits_the_reply() {
    let harness = Harness::new().with_record();
    let mut request = request("icon");
    request.options.attachment = Some(AttachmentInput {
        content_type: Some("image/png".to_owned()),
        size: 100,
        url: "https://cdn.example/icon.png".to_owned(),
    });

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Defer, EditReply("Booster role icon updated.".to_owned())]
    );
}

#[tokio::test]
async fn icon_requires_an_image() {
    let harness = Harness::new().with_record();

    harness.run(&request("icon")).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Defer, EditReply("Role icon image is required".to_owned())]
    );
}

#[tokio::test]
async fn claim_accepts_a_valid_image_attachment() {
    let harness = Harness::new();
    let mut request = request("claim");
    request.options.name = Some("My Booster Role".to_owned());
    request.options.attachment = Some(AttachmentInput {
        content_type: Some("image/png".to_owned()),
        size: 100,
        url: "https://cdn.example/icon.png".to_owned(),
    });

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Defer, EditReply("Booster role created: <@&role-1>".to_owned())]
    );
    assert_eq!(
        harness.repo.updated(),
        vec![(
            "role-1".to_owned(),
            RoleEdit::Icon("https://cdn.example/icon.png".to_owned())
        )]
    );
    assert_eq!(
        harness.store.get(GUILD, USER).unwrap().icon.as_deref(),
        Some("https://cdn.example/icon.png")
    );
}

#[tokio::test]
async fn claim_rejects_a_non_image_attachment() {
    let harness = Harness::new();
    let mut request = request("claim");
    request.options.name = Some("My Booster Role".to_owned());
    request.options.attachment = Some(AttachmentInput {
        content_type: Some("text/plain".to_owned()),
        size: 100,
        url: "https://cdn.example/icon.txt".to_owned(),
    });

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Defer, EditReply("Role icon must be an image".to_owned())]
    );
}

#[tokio::test]
async fn claim_rejects_an_empty_attachment() {
    let harness = Harness::new();
    let mut request = request("claim");
    request.options.name = Some("My Booster Role".to_owned());
    request.options.attachment = Some(AttachmentInput {
        content_type: Some("image/png".to_owned()),
        size: 0,
        url: "https://cdn.example/empty.png".to_owned(),
    });

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Defer, EditReply("Role icon is empty".to_owned())]
    );
}

#[tokio::test]
async fn icon_rejects_an_empty_attachment() {
    let harness = Harness::new().with_record();
    let mut request = request("icon");
    request.options.attachment = Some(AttachmentInput {
        content_type: Some("image/png".to_owned()),
        size: 0,
        url: "https://cdn.example/empty.png".to_owned(),
    });

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Defer, EditReply("Role icon is empty".to_owned())]
    );
}

#[tokio::test]
async fn delete_replies_with_the_success_message() {
    let harness = Harness::new().with_record();

    harness.run(&request("delete")).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Reply {
            content: "Booster role deleted.".to_owned(),
            ephemeral: false
        }]
    );
    assert_eq!(harness.repo.deleted(), vec!["role-1".to_owned()]);
}

#[tokio::test]
async fn admin_delete_requires_the_administrator_permission() {
    let harness = Harness::new().with_record();
    let mut request = request("admin-delete");
    request.options.user_id = Some("other-user".to_owned());

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Reply {
            content: "Administrator permission is required".to_owned(),
            ephemeral: false
        }]
    );
}

#[tokio::test]
async fn admin_delete_removes_the_target_users_role() {
    let store = MemoryStore::seed(vec![BoosterRoleRecord {
        user_id: "other-user".to_owned(),
        ..record()
    }]);
    let harness = Harness {
        store,
        repo: FakeRoleRepository::new(),
        responder: FakeResponder::new(),
    };
    let mut request = request("admin-delete");
    request.is_administrator = true;
    request.options.user_id = Some("other-user".to_owned());

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Reply {
            content: "Booster role deleted by admin.".to_owned(),
            ephemeral: false
        }]
    );
    assert_eq!(harness.repo.deleted(), vec!["role-1".to_owned()]);
}

#[tokio::test]
async fn privacy_replies_ephemerally_with_the_disclosure() {
    let harness = Harness::new();

    harness.run(&request("privacy")).await;

    let calls = harness.responder.calls();
    assert_eq!(calls.len(), 1);
    match &calls[0] {
        Reply { content, ephemeral } => {
            assert!(*ephemeral);
            assert!(content.contains("**What this bot stores about you**"));
            assert!(content.contains("Records are kept at most **29 days**"));
        }
        other => panic!("unexpected call: {other:?}"),
    }
}

#[tokio::test]
async fn mydata_replies_ephemerally_with_the_stored_record() {
    let harness = Harness::new().with_record();

    harness.run(&request("mydata")).await;

    let calls = harness.responder.calls();
    match &calls[0] {
        Reply { content, ephemeral } => {
            assert!(*ephemeral);
            assert!(content.contains("• Discord user id: `user-1` — stored encrypted, never in plaintext"));
            assert!(content.contains("• Role name: My Booster Role"));
        }
        other => panic!("unexpected call: {other:?}"),
    }
}

#[tokio::test]
async fn mydata_replies_that_nothing_is_stored_without_a_record() {
    let harness = Harness::new();

    harness.run(&request("mydata")).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Reply {
            content: "This bot stores nothing about you in this server. Claim a role with `/booster-role claim` and a record will exist for as long as you keep it.".to_owned(),
            ephemeral: true
        }]
    );
}

#[tokio::test]
async fn unknown_subcommands_fail_with_a_message() {
    let harness = Harness::new();

    harness.run(&request("explode")).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Reply {
            content: "Unknown booster-role subcommand".to_owned(),
            ephemeral: false
        }]
    );
}

#[tokio::test]
async fn commands_outside_a_guild_are_rejected() {
    let harness = Harness::new();
    let mut request = request("delete");
    request.guild_id = None;

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Reply {
            content: "This command can only be used in a server".to_owned(),
            ephemeral: false
        }]
    );
}

#[tokio::test]
async fn other_commands_are_ignored() {
    let harness = Harness::new();
    let mut request = request("claim");
    request.command_name = "other-command".to_owned();

    harness.run(&request).await;

    assert!(harness.responder.calls().is_empty());
    assert!(harness.repo.created().is_empty());
}

#[tokio::test]
async fn missing_permissions_are_reported_with_the_friendly_message() {
    let harness = Harness::new().with_record();
    harness.repo.state.lock().unwrap().fail_delete = true;

    harness.run(&request("delete")).await;

    assert_eq!(
        harness.responder.calls(),
        vec![Reply {
            content: "Bot is missing permissions or role position to manage this role.".to_owned(),
            ephemeral: false
        }]
    );
}

#[tokio::test]
async fn a_reply_already_sent_gets_the_error_as_an_ephemeral_follow_up() {
    let harness = Harness::new().with_record();
    harness.repo.state.lock().unwrap().fail_delete = true;
    let mut request = request("delete");
    request.already_replied = true;

    harness.run(&request).await;

    assert_eq!(
        harness.responder.calls(),
        vec![FollowUp {
            content: "Bot is missing permissions or role position to manage this role.".to_owned(),
            ephemeral: true
        }]
    );
}

#[tokio::test]
async fn a_failed_error_reply_is_swallowed() {
    let service = BoosterRoleService::new(
        Arc::new(MemoryStore::new()),
        Arc::new(FakeRoleRepository::new()),
        ServiceOptions::new(10),
    );
    let responder = FakeResponder::failing();

    // Must not panic or return: a failed delivery is logged and swallowed.
    handle_interaction(&request("delete"), &service, &disclosure(), &responder).await;

    assert!(responder.calls().is_empty());
}
