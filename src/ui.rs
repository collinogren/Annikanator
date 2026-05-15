use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use crate::state::AnnikanatorState;

pub struct UIPlugin;

#[derive(Component)]
struct UIElement;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InputFocus>();
        app.add_systems(Startup, init);
        app.add_systems(Update, button_system.run_if(in_state(AnnikanatorState::Warning)));
            app.add_systems(OnExit(AnnikanatorState::Warning), destroy_ui);
    }
}

pub(crate) fn init(mut commands: Commands) {
    commands.spawn((Node {
        align_items: AlignItems::Center,
        flex_direction: FlexDirection::Column,
        align_content: AlignContent::Center,
        align_self: AlignSelf::Center,
        margin: UiRect::all(px(25.0)),
        row_gap: px(25),
        ..default()
    }, children![warning_text(), button()])).insert(UIElement);
}


fn warning_text() -> impl Bundle {
    (
        Node {
            align_self: AlignSelf::Center,
            align_content: AlignContent::Center,
            max_width: percent(75.0),
            ..default()
        },
        Text::new("
WARNING: PHOTOSENSITIVITY/EPILEPSY SEIZURES

READ THIS NOTICE BEFORE PLAYING

A very small percentage of people may experience epileptic seizures or blackouts when exposed to certain kinds of flashing lights or light patterns. These persons, or even people who have no history of seizures or epilepsy, may experience epileptic symptoms or seizures while playing video games.

If you or any of your relatives has an epileptic condition or has had seizures of any kind, consult your physician before playing any video game.

IMMEDIATELY DISCONTINUE use and consult a physician if you or your child experience any of the following symptoms: dizziness, altered vision, eye or muscle twitching, involuntary movements, loss of awareness, disorientation, or convulsions. Parents should watch for or ask their children about the above symptoms.

You may reduce risk of photosensitive epileptic seizures by taking the following precautions: sit farther from the screen, use a smaller screen, play in a well-lit room, do not play when you are drowsy or fatigued.
"),
        TextColor(Color::WHITE),
        TextLayout::new_with_justify(Justify::Center),
        )
}

const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);
const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.35, 0.35);

fn button_system(
    mut input_focus: ResMut<InputFocus>,
    mut interaction_query: Query<
        (
            Entity,
            &Interaction,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut Button,
            &Children,
        ),
        Changed<Interaction>,
    >,
    mut next_state: ResMut<NextState<AnnikanatorState>>
) {
    for (entity, interaction, mut color, mut border_color, mut button, _) in
        &mut interaction_query
    {
        match *interaction {
            Interaction::Pressed => {
                input_focus.set(entity);
                *color = PRESSED_BUTTON.into();
                *border_color = BorderColor::all(Color::WHITE);

                // The accessibility system's only update the button's state when the `Button` component is marked as changed.
                button.set_changed();

                next_state.set(AnnikanatorState::Annikanate);
            }
            Interaction::Hovered => {
                input_focus.set(entity);
                *color = HOVERED_BUTTON.into();
                *border_color = BorderColor::all(Color::WHITE);
                button.set_changed();
            }
            Interaction::None => {
                input_focus.clear();
                *color = NORMAL_BUTTON.into();
                *border_color = BorderColor::all(Color::BLACK);
            }
        }
    }
}

fn button() -> impl Bundle {
    (
        Node {
            width: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Button,
            Node {
                width: px(750),
                height: px(65),
                border: UiRect::all(px(5)),
                // horizontally center child text
                justify_content: JustifyContent::Center,
                // vertically center child text
                align_items: AlignItems::Center,
                ..default()
            },
            BorderColor::all(Color::WHITE),
            BorderRadius::MAX,
            BackgroundColor(Color::BLACK),
            children![(
                Text::new("I accept the risk. Seizure Time!"),
                TextFont {
                    font_size: 33.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.9, 0.9)),
                TextShadow::default(),
            )]
        )],
    )
}

fn destroy_ui(
    mut commands: Commands,
    ui_elements: Query<Entity, With<UIElement>>,
) {
    for ui_element in ui_elements.iter() {
        commands.entity(ui_element).despawn();
    }
}
