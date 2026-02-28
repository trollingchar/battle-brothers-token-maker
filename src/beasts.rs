use std::collections::HashMap;
use imageproc::image::RgbaImage;
use imageproc::image::imageops::{flip_horizontal_in_place, overlay, resize, FilterType};
use crate::print_sprite;

pub fn direwolf(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_direwolf_02");
    print_sprite(&mut image, &all, "entity_4", "bust_direwolf_02_head");
    image.save("2/direwolf.png").unwrap();
}

pub fn direwolf_frenzied(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_direwolf_02");
    print_sprite(&mut image, &all, "entity_4", "bust_direwolf_02_head");
    print_sprite(&mut image, &all, "entity_4", "bust_direwolf_02_head_frenzy");
    image.save("2/direwolf-frenzied.png").unwrap();
}

pub fn hyena(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_2", "bust_hyena_03");
    print_sprite(&mut image, &all, "entity_2", "bust_hyena_03_head");
    image.save("2/hyena.png").unwrap();
}

pub fn hyena_frenzied(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_2", "bust_hyena_05");
    print_sprite(&mut image, &all, "entity_2", "bust_hyena_05_head");
    image.save("2/hyena-frenzied.png").unwrap();
}

pub fn ifrit_1(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_2", "bust_golem_body_01_small");
    image.save("2/ifrit-1.png").unwrap();
}

pub fn ifrit_2(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_2", "bust_golem_body_01_medium");
    image.save("2/ifrit-2.png").unwrap();
}

pub fn ifrit_3(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_2", "bust_golem_body_01_big");
    image.save("2/ifrit-3.png").unwrap();
}

pub fn snake(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_2", "bust_snake_01_head_01");
    image.save("2/snake.png").unwrap();
}

pub fn ghoul_1(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_ghoul_body_01");
    print_sprite(&mut image, &all, "entity_4", "bust_ghoul_head_01");
    image.save("2/ghoul-1.png").unwrap();
}

pub fn ghoul_2(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_ghoul_body_02");
    print_sprite(&mut image, &all, "entity_4", "bust_ghoul_02_head_01");
    image.save("2/ghoul-2.png").unwrap();
}

pub fn ghoul_3(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_ghoul_body_03");
    print_sprite(&mut image, &all, "entity_4", "bust_ghoul_03_head_01");
    image.save("2/ghoul-3.png").unwrap();
}

pub fn ghoul_4(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_ghoul_body_04");
    print_sprite(&mut image, &all, "entity_4", "bust_ghoul_04_head_01");
    image.save("2/ghoul-4.png").unwrap();
}

pub fn lindwurm(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_lindwurm_body_01");
    print_sprite(&mut image, &all, "entity_4", "bust_lindwurm_head_01");
    image.save("2/lindwurm.png").unwrap();
}

pub fn lindwurm_tail(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_lindwurm_tail_01");
    image.save("2/lindwurm-tail.png").unwrap();
}

pub fn unhold_frost(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_unhold_body_01");
    print_sprite(&mut image, &all, "entity_4", "bust_unhold_head_01");
    image.save("2/unhold-frost.png").unwrap();
}

pub fn unhold_frost_armored(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(200, 200);
    print_sprite(&mut image, &all, "entity_5", "bust_base_wildmen_01");
    print_sprite(&mut image, &all, "entity_4", "bust_unhold_body_01");
    print_sprite(&mut image, &all, "entity_5", "bust_armored_unhold_body_01");
    print_sprite(&mut image, &all, "entity_4", "bust_unhold_head_01");
    print_sprite(&mut image, &all, "entity_5", "bust_armored_unhold_head_01");
    image.save("2/unhold-frost-armored.png").unwrap();
}

pub fn unhold(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_unhold_body_02");
    print_sprite(&mut image, &all, "entity_4", "bust_unhold_head_02");
    image.save("2/unhold.png").unwrap();
}

pub fn unhold_armored(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_5", "bust_base_wildmen_01");
    print_sprite(&mut image, &all, "entity_4", "bust_unhold_body_02");
    print_sprite(&mut image, &all, "entity_5", "bust_armored_unhold_body_02");
    print_sprite(&mut image, &all, "entity_4", "bust_unhold_head_02");
    print_sprite(&mut image, &all, "entity_5", "bust_armored_unhold_head_02");
    image.save("2/unhold-armored.png").unwrap();
}

pub fn unhold_bog(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_unhold_body_03");
    print_sprite(&mut image, &all, "entity_4", "bust_unhold_head_03");
    image.save("2/unhold-bog.png").unwrap();
}

pub fn spider(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    let mut imag2 = RgbaImage::new(180, 240);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut imag2, &all, "entity_4", "bust_spider_legs_back");
    print_sprite(&mut imag2, &all, "entity_4", "bust_spider_body_01");
    print_sprite(&mut imag2, &all, "entity_4", "bust_spider_legs_front");
    print_sprite(&mut imag2, &all, "entity_4", "bust_spider_head_01");
    overlay(&mut image, &resize(&imag2, 150, 200, FilterType::Gaussian), 0, 0);
    image.save("2/spider.png").unwrap();
}

pub fn alp(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_alp_body_01");
    print_sprite(&mut image, &all, "entity_4", "bust_alp_head_01");
    image.save("2/alp.png").unwrap();
}

pub fn hexe(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_hexen_body_01");
    print_sprite(&mut image, &all, "entity_4", "bust_hexen_head_01");
    print_sprite(&mut image, &all, "entity_4", "bust_hexen_hair_01");
    image.save("2/hexe.png").unwrap();
}

pub fn schrat(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_schrat_body_01");
    print_sprite(&mut image, &all, "entity_4", "bust_schrat_head_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_4", "bust_schrat_shield_01");
    flip_horizontal_in_place(&mut image);
    image.save("2/schrat.png").unwrap();
}

pub fn schrat_mini(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_schrat_body_small_01");
    image.save("2/schrat-mini.png").unwrap();
}

pub fn ijirok(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(200, 250);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_5", "bust_trickster_god_body_01");
    print_sprite(&mut image, &all, "entity_5", "bust_trickster_god_head_01");
    image.save("2/ijirok.png").unwrap();
}

pub fn kraken(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(250, 500);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_kraken_body_01");
    image.save("2/kraken.png").unwrap();
}

pub fn kraken_tentacle_1(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_kraken_tentacle_01");
    image.save("2/kraken-tentacle-1.png").unwrap();
}

pub fn kraken_tentacle_2(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(200, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    print_sprite(&mut image, &all, "entity_4", "bust_kraken_tentacle_02");
    image.save("2/kraken-tentacle-2.png").unwrap();
}