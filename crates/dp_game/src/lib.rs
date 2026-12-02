//! Bevy presentation adapter and entry point for Dead Perimeter.

use bevy::prelude::*;
use bevy::winit::WinitSettings;

/// Toxic-green accent from the GDD theme tokens (GDD 7.2).
const ACCENT_TOXIC: Color = Color::srgb(0.486, 1.0, 0.227);

/// Portrait reference width in logical pixels.
const REFERENCE_WIDTH: u32 = 540;

/// Portrait reference height in logical pixels.
const REFERENCE_HEIGHT: u32 = 960;

/// Starts the game application.
///
/// `#[bevy_main]` adds the Android/iOS entry glue; the desktop binary calls
/// this function from `src/main.rs`.
#[bevy_main]
pub fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Dead Perimeter".to_owned(),
                resolution: (REFERENCE_WIDTH, REFERENCE_HEIGHT).into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        // Mobile devices burn less battery when the loop idles without input.
        .insert_resource(WinitSettings::mobile())
        .add_systems(Startup, spawn_placeholder_screen)
        .run();
}

/// Draws the Phase 0 placeholder: title and build status, centred on screen.
fn spawn_placeholder_screen(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(12.0),
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                Text::new("DEAD PERIMETER"),
                TextFont {
                    font_size: FontSize::Px(42.0),
                    ..default()
                },
                TextColor(ACCENT_TOXIC),
            ));
            parent.spawn((
                Text::new("Phase 0 - workspace online"),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
            ));
        });
}
