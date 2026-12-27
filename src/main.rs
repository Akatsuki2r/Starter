use macroquad::prelude::*;

mod player;


use player::Player;

#[macroquad::main("Starter")]
async fn main() {
    loop {
        clear_background(BLACK);

        draw_text("WELCOME TO STARTER", 40.0, 60.0, 40.0, WHITE);

        let my_character = Player {
            height: 40.0,
            width: 40.0,
            name: String::from("Nigga"),
            level: 0,
            position: (100.0, 100.0)
        };

        my_character.drawcharacter();
        my_character.character_name_and_level();

        next_frame().await;
    }
}
