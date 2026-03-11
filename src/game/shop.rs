use bevy::prelude::*;

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, spawn_shop_ui)
            .add_systems(Update, shop_button_system);
    }
}

#[derive(Component)]
struct BuySwordButton;

fn spawn_shop_ui(mut commands: Commands) {

    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::FlexEnd,
            align_items: AlignItems::FlexEnd,
            ..default()
        },
        children![(
            Button,
            Node {
                width: Val::Px(150.0),
                height: Val::Px(50.0),
                margin: UiRect::all(Val::Px(10.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.2,0.2,0.8)),
            BuySwordButton,
            children![(
                Text::new("Buy Sword"),
                TextFont::default(),
                TextColor(Color::WHITE),
            )]
        )]
    ));
}

fn shop_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<BuySwordButton>)
    >
) {

    for (interaction, mut color) in &mut interaction_query {

        match *interaction {

            Interaction::Pressed => {
                println!("Sword achetée !");
            }

            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgb(0.4,0.4,1.0));
            }

            Interaction::None => {
                *color = BackgroundColor(Color::srgb(0.2,0.2,0.8));
            }

        }

    }
}