use std::collections::HashSet;

use poise::serenity_prelude as serenity;

use crate::{
    api::CollectionResponse,
    bot::{Context, Error},
    utils::{interactions::restrict_interaction_access, string::truncate},
};

const MAX_SELECT_MENU_ITEMS: usize = 25; // 25 rows per dropdown on Discord
const MAX_EMBED_DESCRIPTION_CHARS: usize = 3500;

const SELECT_COLLECTION_INTERACTION_ID: &str = "collections_select";
const ROOT_PREVIOUS_INTERACTION_ID: &str = "collections_root_previous";
const ROOT_NEXT_INTERACTION_ID: &str = "collections_root_next";
const CHILD_PREVIOUS_INTERACTION_ID: &str = "collections_child_previous";
const CHILD_NEXT_INTERACTION_ID: &str = "collections_child_next";
const RETURN_TO_ROOT_INTERACTION_ID: &str = "collections_return_to_root";

fn get_total_collection_problems(collection: &CollectionResponse) -> usize {
    fn collect_problem_ids(collection: &CollectionResponse, problem_ids: &mut HashSet<u64>) {
        problem_ids.extend(collection.problem_ids.iter());
        collection
            .children
            .iter()
            .for_each(|child| collect_problem_ids(child, problem_ids));
    }

    let mut problem_ids = HashSet::new();
    collect_problem_ids(collection, &mut problem_ids);

    problem_ids.len()
}

fn get_collections_root_view(
    collections: &[CollectionResponse],
    dropdown_page: usize,
) -> (serenity::CreateEmbed, Vec<serenity::CreateActionRow>) {
    let total_dropdown_pages = collections.len().div_ceil(MAX_SELECT_MENU_ITEMS);
    let start = dropdown_page * MAX_SELECT_MENU_ITEMS;
    let end = (start + MAX_SELECT_MENU_ITEMS).min(collections.len());

    let options = collections[start..end]
        .iter()
        .map(|collection| {
            serenity::CreateSelectMenuOption::new(
                truncate(&collection.name, 100),
                collection.id.to_string(),
            )
            .description(format!(
                "{} {}, {} {}",
                get_total_collection_problems(collection),
                if get_total_collection_problems(collection) == 1 {
                    "problem"
                } else {
                    "problems"
                },
                collection.children.len(),
                if collection.children.len() == 1 {
                    "subcollection"
                } else {
                    "subcollections"
                }
            ))
        })
        .collect();

    let select = serenity::CreateSelectMenu::new(
        SELECT_COLLECTION_INTERACTION_ID,
        serenity::CreateSelectMenuKind::String { options },
    )
    .placeholder("Choose a collection to inspect");

    let mut rows = vec![serenity::CreateActionRow::SelectMenu(select)];

    if total_dropdown_pages > 1 {
        // only show nav buttons if there is more than 1 page
        rows.push(serenity::CreateActionRow::Buttons(vec![
            serenity::CreateButton::new(ROOT_PREVIOUS_INTERACTION_ID)
                .label("Previous")
                .style(serenity::ButtonStyle::Secondary)
                .disabled(dropdown_page == 0),
            serenity::CreateButton::new(ROOT_NEXT_INTERACTION_ID)
                .label("Next")
                .style(serenity::ButtonStyle::Secondary)
                .disabled(dropdown_page + 1 >= total_dropdown_pages),
        ]));
    }

    let embed = serenity::CreateEmbed::new()
        .title("All Collections")
        .description("Select a collection from the dropdown to view its subcollections.")
        .timestamp(serenity::Timestamp::now())
        .footer(serenity::CreateEmbedFooter::new(format!(
            "Page {} of {}",
            dropdown_page + 1,
            total_dropdown_pages.max(1),
        )))
        .color(serenity::colours::branding::BLURPLE);

    (embed, rows)
}

fn get_collections_parent_view(
    parent: &CollectionResponse,
    children: &[CollectionResponse],
    dropdown_page: usize,
) -> (serenity::CreateEmbed, Vec<serenity::CreateActionRow>) {
    let total_dropdown_pages = children.len().div_ceil(MAX_SELECT_MENU_ITEMS);
    let start = dropdown_page * MAX_SELECT_MENU_ITEMS;
    let end = (start + MAX_SELECT_MENU_ITEMS).min(children.len());

    let options = children[start..end]
        .iter()
        .map(|collection| {
            serenity::CreateSelectMenuOption::new(
                truncate(&collection.name, 100),
                collection.id.to_string(),
            )
            .description(format!(
                "{} {}, {} {}",
                get_total_collection_problems(collection),
                if get_total_collection_problems(collection) == 1 {
                    "problem"
                } else {
                    "problems"
                },
                collection.children.len(),
                if collection.children.len() == 1 {
                    "subcollection"
                } else {
                    "subcollections"
                }
            ))
        })
        .collect();

    let select = serenity::CreateSelectMenu::new(
        SELECT_COLLECTION_INTERACTION_ID,
        serenity::CreateSelectMenuKind::String { options },
    )
    .placeholder("Choose a subcollection to inspect");

    let mut rows = Vec::new();

    if !children.is_empty() {
        rows.push(serenity::CreateActionRow::SelectMenu(select))
    }

    if total_dropdown_pages > 1 {
        rows.push(serenity::CreateActionRow::Buttons(vec![
            serenity::CreateButton::new(ROOT_PREVIOUS_INTERACTION_ID)
                .label("Previous")
                .style(serenity::ButtonStyle::Secondary)
                .disabled(dropdown_page == 0),
            serenity::CreateButton::new(ROOT_NEXT_INTERACTION_ID)
                .label("Next")
                .style(serenity::ButtonStyle::Secondary)
                .disabled(dropdown_page + 1 >= total_dropdown_pages),
        ]));
    }

    let embed = serenity::CreateEmbed::new()
        .title(format!("{} Collection", parent.name))
        .description(format!(
            "Browse and inspect the **{}** collection.",
            parent.name,
        ))
        .field("Collection ID", format!("`#{}`", parent.id), true)
        .field("Subcollections", children.len().to_string(), true)
        .field(
            "Problems",
            get_total_collection_problems(parent).to_string(),
            true,
        )
        .timestamp(serenity::Timestamp::now())
        .footer(serenity::CreateEmbedFooter::new(format!(
            "Page {} of {}",
            dropdown_page + 1,
            total_dropdown_pages.max(1),
        )))
        .color(serenity::colours::branding::FUCHSIA);

    (embed, rows)
}

fn get_collection_child_pages(collection: &CollectionResponse) -> Vec<String> {
    let problems = get_total_collection_problems(collection);

    if collection.children.is_empty() {
        if problems == 0 {
            return vec![String::from(
                "This collection has no problems or subcollections.",
            )];
        } else {
            return vec![format!(
                "This collection has **{} distinct {}** but no subcollections.",
                problems,
                if problems == 1 { "problem" } else { "problems" }
            )];
        }
    }

    let metadata = format!(
        "This collection has **{} distinct {}** across itself and **{} {}**.",
        problems,
        if problems == 1 { "problem" } else { "problems" },
        collection.children.len(),
        if collection.children.len() == 1 {
            "subcollection"
        } else {
            "subcollections"
        }
    );

    let mut pages = Vec::new();
    let mut current_page = metadata.clone();

    for child in &collection.children {
        let name = truncate(&child.name, 120);
        let entry = format!(
            concat!("\n\n", "- **{}** (`#{}`)\n", "  - {} {}, {} {}",),
            name,
            child.id,
            get_total_collection_problems(child),
            if get_total_collection_problems(child) == 1 {
                "problem"
            } else {
                "problems"
            },
            child.children.len(),
            if child.children.len() == 1 {
                "subcollection"
            } else {
                "subcollections"
            }
        );

        // if adding the new entry exceeds the embed description char limit, push the current page
        // and start a new page
        if !current_page.is_empty()
            && current_page.chars().count() + entry.chars().count() > MAX_EMBED_DESCRIPTION_CHARS
        {
            pages.push(current_page);
            current_page = metadata.clone();
        }

        current_page.push_str(&entry);
    }

    if !current_page.is_empty() {
        pages.push(current_page);
    }

    pages
}

fn get_collection_child_view(
    collection: &CollectionResponse,
    list_pages: &[String],
    page: usize,
) -> (serenity::CreateEmbed, Vec<serenity::CreateActionRow>) {
    let total_list_pages = list_pages.len().max(1); // must be at least 1 page

    let description = list_pages
        .get(page)
        .map(String::as_str)
        .unwrap_or("No subcollections found.");

    let embed = serenity::CreateEmbed::new()
        .title(format!(
            "{} Collection (`#{}`)",
            collection.name, collection.id
        ))
        .description(description)
        .timestamp(serenity::Timestamp::now())
        .footer(serenity::CreateEmbedFooter::new(format!(
            "Page {} of {}",
            page + 1,
            total_list_pages,
        )))
        .color(serenity::colours::branding::GREEN);

    let buttons = serenity::CreateActionRow::Buttons(vec![
        serenity::CreateButton::new(CHILD_PREVIOUS_INTERACTION_ID)
            .label("Previous")
            .style(serenity::ButtonStyle::Secondary)
            .disabled(page == 0),
        serenity::CreateButton::new(CHILD_NEXT_INTERACTION_ID)
            .label("Next")
            .style(serenity::ButtonStyle::Secondary)
            .disabled(page + 1 >= total_list_pages),
        serenity::CreateButton::new(RETURN_TO_ROOT_INTERACTION_ID)
            .label("Return")
            .style(serenity::ButtonStyle::Primary),
    ]);

    (embed, vec![buttons])
}

/// Browse available problem collections.
#[poise::command(slash_command)]
pub async fn collections(
    ctx: Context<'_>,
    #[description = "The ID of the parent collection to inspect. Leave blank to see view all top-level collections."]
    id: Option<u64>,
) -> Result<(), Error> {
    ctx.defer().await?;

    let parent_collection: Option<CollectionResponse> = if let Some(id) = id {
        match ctx
            .data()
            .platform_client
            .get_collection(ctx.author(), id)
            .await
        {
            Ok(collection) => Some(collection),
            Err(error) => {
                let embed = serenity::CreateEmbed::new()
                    .title("Error Loading Collection")
                    .description(format!(
                        "Failed to load the collection with ID `#{}`.\n\n{}",
                        id, error
                    ))
                    .timestamp(serenity::Timestamp::now())
                    .color(serenity::colours::branding::RED);

                ctx.send(poise::CreateReply::default().embed(embed).ephemeral(true))
                    .await?;

                return Ok(());
            }
        }
    } else {
        None
    };

    let collections = if let Some(parent_collection) = &parent_collection {
        parent_collection.children.clone()
    } else {
        ctx.data()
            .platform_client
            .get_collections(ctx.author())
            .await?
    };

    if collections.is_empty() && parent_collection.is_none() {
        let embed = serenity::CreateEmbed::new()
            .title("No Available Collections")
            .description("There are no available collections to view.")
            .timestamp(serenity::Timestamp::now())
            .color(serenity::colours::branding::RED);
        ctx.send(poise::CreateReply::default().embed(embed).ephemeral(true))
            .await?;
        return Ok(());
    }

    let mut root_dropdown_page = 0;
    let mut root_selected_collection_idx: Option<usize> = None;
    let mut child_collection_page = 0;

    let (embed, components) = if let Some(parent_collection) = &parent_collection {
        get_collections_parent_view(parent_collection, &collections, root_dropdown_page)
    } else {
        get_collections_root_view(&collections, root_dropdown_page)
    };

    let reply = ctx
        .send(
            poise::CreateReply::default()
                .embed(embed)
                .components(components),
        )
        .await?;

    let message = reply.message().await?;
    let serenity_ctx = ctx.serenity_context();

    while let Some(interaction) = serenity::ComponentInteractionCollector::new(serenity_ctx)
        .message_id(message.id)
        .await
    {
        if !restrict_interaction_access(ctx, &interaction).await? {
            continue;
        }

        let custom_id = interaction.data.custom_id.as_str();

        let (embed, components) = match custom_id {
            SELECT_COLLECTION_INTERACTION_ID => {
                let serenity::ComponentInteractionDataKind::StringSelect { values } =
                    &interaction.data.kind
                else {
                    continue;
                };

                // get selected collection as string
                let Some(value) = values.first() else {
                    continue;
                };

                // convert to u64 collection ID
                let Ok(collection_id) = value.parse::<u64>() else {
                    continue;
                };

                // get index of collection ID
                let Some(collection_idx) = collections
                    .iter()
                    .position(|collection| collection.id == collection_id)
                else {
                    continue;
                };

                root_selected_collection_idx = Some(collection_idx);
                child_collection_page = 0;

                let collection = &collections[collection_idx];
                let pages = get_collection_child_pages(collection);

                get_collection_child_view(collection, &pages, child_collection_page)
            }
            ROOT_PREVIOUS_INTERACTION_ID => {
                root_dropdown_page = root_dropdown_page.saturating_sub(1);
                get_collections_root_view(&collections, root_dropdown_page)
            }
            ROOT_NEXT_INTERACTION_ID => {
                let total_dropdown_pages = collections.len().div_ceil(MAX_SELECT_MENU_ITEMS);
                root_dropdown_page =
                    (root_dropdown_page + 1).min(total_dropdown_pages.saturating_sub(1));
                get_collections_root_view(&collections, root_dropdown_page)
            }
            CHILD_PREVIOUS_INTERACTION_ID | CHILD_NEXT_INTERACTION_ID => {
                let Some(collection_idx) = root_selected_collection_idx else {
                    continue;
                };

                let collection = &collections[collection_idx];
                let pages = get_collection_child_pages(collection);

                if custom_id == CHILD_PREVIOUS_INTERACTION_ID {
                    child_collection_page = child_collection_page.saturating_sub(1);
                } else {
                    child_collection_page =
                        (child_collection_page + 1).min(pages.len().saturating_sub(1));
                }

                get_collection_child_view(collection, &pages, child_collection_page)
            }
            RETURN_TO_ROOT_INTERACTION_ID => {
                root_selected_collection_idx = None;
                child_collection_page = 0;

                if let Some(parent_collection) = &parent_collection {
                    get_collections_parent_view(parent_collection, &collections, root_dropdown_page)
                } else {
                    get_collections_root_view(&collections, root_dropdown_page)
                }
            }
            _ => continue,
        };

        interaction
            .create_response(
                serenity_ctx,
                serenity::CreateInteractionResponse::UpdateMessage(
                    serenity::CreateInteractionResponseMessage::new()
                        .embed(embed)
                        .components(components),
                ),
            )
            .await?;
    }

    Ok(())
}
