//! The How to Play guide (onboarding FR-001 to FR-006).

use bevy::prelude::*;

use crypt_core::combat::SLOTS;
use crypt_core::guide::{Example, count, pages};

use crate::art::Art;
use crate::hud::{example_view, spawn_example};
use crate::input::Buttons;
use crate::run::AppState;
use crate::ui::{self, palette};

pub struct GuidePlugin;

impl Plugin for GuidePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GuideSeen>()
            .add_systems(OnEnter(AppState::Guide), spawn_guide)
            .add_systems(
                Update,
                (navigate_guide, draw_guide)
                    .chain()
                    .run_if(in_state(AppState::Guide)),
            );
    }
}

/// The open guide: its page, and where leaving it goes.
#[derive(Resource, Debug, PartialEq, Eq)]
pub struct Guide {
    page: usize,
    then: AppState,
}

impl Guide {
    /// The guide on its first page, leaving to `then` (onboarding FR-001,
    /// FR-002).
    pub fn new(then: AppState) -> Self {
        Guide { page: 0, then }
    }
}

/// Whether the guide has opened this session (onboarding FR-002).
#[derive(Resource, Default)]
pub struct GuideSeen(pub bool);

/// Where Start goes: the guide the first time in a session, else the run
/// (onboarding FR-002).
pub fn start(seen: &mut GuideSeen) -> Option<Guide> {
    if seen.0 {
        return None;
    }
    seen.0 = true;
    Some(Guide::new(AppState::Run))
}

/// How to Play on the title screen: the guide, leaving to the title, and
/// Start no longer opens it (onboarding FR-001, FR-002).
pub fn how_to_play(seen: &mut GuideSeen) -> Guide {
    seen.0 = true;
    Guide::new(AppState::Title)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GuideKey {
    Next,
    Back,
    Enter,
    Escape,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    To(usize),
    Leave,
}

/// onboarding FR-003: Right or Enter goes on, Enter on the last page leaves,
/// Left goes back to the first page at most, and Escape leaves.
fn turn(page: usize, count: usize, key: GuideKey) -> Turn {
    let last = count - 1;
    match key {
        GuideKey::Next => Turn::To((page + 1).min(last)),
        GuideKey::Enter if page == last => Turn::Leave,
        GuideKey::Enter => Turn::To(page + 1),
        GuideKey::Back => Turn::To(page.saturating_sub(1)),
        GuideKey::Escape => Turn::Leave,
    }
}

/// The keys, as the page shows them.
fn footer(page: usize, count: usize, then: AppState) -> String {
    let enter = if page + 1 < count {
        "Enter (A): next page"
    } else if then == AppState::Run {
        "Enter (A): start the run"
    } else {
        "Enter (A): back to the title"
    };
    let escape = if then == AppState::Run {
        "Esc (B): skip to the run"
    } else {
        "Esc (B): back to the title"
    };
    format!("Left/Right: turn the page      {enter}      {escape}")
}

/// What is written over an example cell: its count when the examples are a
/// whole measure, as on the staff, and else nothing.
fn example_header(examples: &[Example], i: usize) -> String {
    if examples.len() == usize::from(SLOTS) {
        count(i as u8 + 1)
    } else {
        String::new()
    }
}

/// What is written under an example cell when the examples are not a whole
/// measure: what to do with it. Under the cell, so it never covers the key.
fn example_caption(examples: &[Example], i: usize) -> String {
    if examples.len() == usize::from(SLOTS) {
        return String::new();
    }
    match examples[i] {
        Example::Enemy(_, m) if m.parryable() => "parry it",
        Example::Enemy(..) => "block it",
        Example::Note(_) => "yours",
        Example::Rest(_) => "rest",
        Example::Empty => "",
    }
    .to_string()
}

/// The guide's screen; its page is drawn by `draw_guide`.
#[derive(Component)]
struct GuideScreen;
/// The current page's contents, rebuilt when the page turns.
#[derive(Component)]
struct GuidePage;

fn spawn_guide(mut commands: Commands) {
    commands.spawn((
        ui::centred_screen(),
        DespawnOnExit(AppState::Guide),
        GuideScreen,
    ));
}

fn navigate_guide(keys: Buttons, mut guide: ResMut<Guide>, mut next: ResMut<NextState<AppState>>) {
    let key = if keys.just_pressed(KeyCode::ArrowRight) {
        GuideKey::Next
    } else if keys.just_pressed(KeyCode::ArrowLeft) {
        GuideKey::Back
    } else if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        GuideKey::Enter
    } else if keys.just_pressed(KeyCode::Escape) {
        GuideKey::Escape
    } else {
        return;
    };
    match turn(guide.page, pages().len(), key) {
        Turn::To(page) => {
            if guide.page != page {
                guide.page = page;
            }
        }
        Turn::Leave => next.set(guide.then),
    }
}

fn draw_guide(
    mut commands: Commands,
    guide: Res<Guide>,
    art: Res<Art>,
    screen: Query<Entity, With<GuideScreen>>,
    old: Query<Entity, With<GuidePage>>,
    mut drawn: Local<Option<usize>>,
) {
    let Ok(screen) = screen.single() else {
        return;
    };
    if *drawn == Some(guide.page) && !old.is_empty() {
        return;
    }
    *drawn = Some(guide.page);
    for e in &old {
        commands.entity(e).despawn();
    }
    let pages = pages();
    let page = &pages[guide.page];
    commands.entity(screen).with_children(|s| {
        s.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(12.0),
                ..default()
            },
            GuidePage,
        ))
        .with_children(|p| {
            p.spawn(ui::text("HOW TO PLAY", 18.0, palette::SUBTLE));
            p.spawn(ui::text(page.title, 40.0, palette::GOLD));
            p.spawn(ui::text(
                format!("{} / {}", guide.page + 1, pages.len()),
                16.0,
                palette::SUBTLE,
            ));
            p.spawn(Node {
                width: Val::Px(900.0),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|body| {
                body.spawn(ui::text(page.lines.join("\n"), 18.0, palette::TEXT));
            });
            if !page.examples.is_empty() {
                p.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    for (i, &example) in page.examples.iter().enumerate() {
                        row.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|column| {
                            let header = example_header(&page.examples, i);
                            spawn_example(column, &header, example_view(example), &art);
                            let caption = example_caption(&page.examples, i);
                            if !caption.is_empty() {
                                column.spawn(ui::text(caption, 14.0, palette::SUBTLE));
                            }
                        });
                    }
                });
            }
            p.spawn(ui::text(
                footer(guide.page, pages.len(), guide.then),
                15.0,
                palette::SUBTLE,
            ));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crypt_core::card::Card;
    use crypt_core::enemy::{EnemyKind, Move};

    #[test]
    fn pages_turn_forward_and_back_within_the_guide() {
        assert_eq!(turn(0, 6, GuideKey::Next), Turn::To(1));
        assert_eq!(turn(5, 6, GuideKey::Next), Turn::To(5), "Right stops");
        assert_eq!(turn(2, 6, GuideKey::Back), Turn::To(1));
        assert_eq!(turn(0, 6, GuideKey::Back), Turn::To(0), "Left stops");
    }

    #[test]
    fn enter_goes_on_and_leaves_from_the_last_page() {
        assert_eq!(turn(0, 6, GuideKey::Enter), Turn::To(1));
        assert_eq!(turn(4, 6, GuideKey::Enter), Turn::To(5));
        assert_eq!(turn(5, 6, GuideKey::Enter), Turn::Leave);
        assert_eq!(turn(2, 6, GuideKey::Escape), Turn::Leave);
    }

    #[test]
    fn the_first_start_of_a_session_opens_the_guide() {
        let mut seen = GuideSeen::default();
        assert_eq!(start(&mut seen), Some(Guide::new(AppState::Run)));
        assert_eq!(start(&mut seen), None, "later Starts go straight in");
    }

    #[test]
    fn reading_the_guide_from_the_title_spares_start_from_it() {
        let mut seen = GuideSeen::default();
        assert_eq!(how_to_play(&mut seen), Guide::new(AppState::Title));
        assert_eq!(start(&mut seen), None);
        assert_eq!(
            how_to_play(&mut seen),
            Guide::new(AppState::Title),
            "always opens"
        );
    }

    #[test]
    fn the_footer_says_where_leaving_goes() {
        assert_eq!(
            footer(0, 6, AppState::Run),
            "Left/Right: turn the page      Enter (A): next page      Esc (B): skip to the run"
        );
        assert!(footer(5, 6, AppState::Run).contains("Enter (A): start the run"));
        assert!(footer(5, 6, AppState::Title).contains("Enter (A): back to the title"));
        assert!(footer(5, 6, AppState::Title).contains("Esc (B): back to the title"));
    }

    #[test]
    fn a_measure_of_examples_is_headed_by_count() {
        let measure = &pages()[0].examples;
        assert_eq!(example_header(measure, 0), "1");
        assert_eq!(example_header(measure, 7), "8");
        assert_eq!(example_caption(measure, 0), "");
    }

    #[test]
    fn a_few_examples_are_captioned_underneath_with_what_they_are() {
        let few = [
            Example::Enemy(EnemyKind::Skeleton, Move::Strike),
            Example::Enemy(EnemyKind::GreenSlime, Move::Splat),
            Example::Note(Card::StickStrike),
            Example::Rest(Card::GuardRoll),
            Example::Empty,
        ];
        let captions: Vec<String> = (0..few.len()).map(|i| example_caption(&few, i)).collect();
        assert_eq!(captions, ["parry it", "block it", "yours", "rest", ""]);
        assert!((0..few.len()).all(|i| example_header(&few, i).is_empty()));
    }
}
