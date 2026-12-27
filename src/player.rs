use macroquad::prelude::*;

#[derive(Debug)]
pub struct Player {
    pub height: f32,
    pub width: f32,
    pub name: String,
    pub level: u32,
    pub position: (f32, f32),
    //idk if I should add the size but I think I should
}

impl Player {
    pub fn drawcharacter(&self) {
        draw_rectangle(self.position.0, self.position.1, self.width, self.height, YELLOW);
        //im stuck on how to draw my character 
    }

    pub fn character_name_and_level (&self) {

        let character_north = self.position.1 - 5.5;
        let level_and_name = format!("{} (Lvl {})", self.name, self.level);
        draw_text(&level_and_name, self.position.0, character_north, 12.0, MAROON);
        
    }
}

