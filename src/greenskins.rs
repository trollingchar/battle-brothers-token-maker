use std::collections::HashMap;
use imageproc::image::RgbaImage;
use imageproc::image::imageops::flip_horizontal_in_place;
use crate::{print_sprite, print_sprite_offset};

pub fn goblin_skirmisher_1(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_goblins");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_body");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_armor_01");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_head_01");
    // print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_helmet_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_goblin_weapon_03");
    print_sprite(&mut image, &all, "entity_icons", "icon_throwing_net");
    flip_horizontal_in_place(&mut image);
    image.save("3/goblin-skirmisher-1.png").unwrap();
}

pub fn goblin_skirmisher_2(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_goblins");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_body");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_armor_02");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_head_01");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_helmet_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_goblin_weapon_04");
    flip_horizontal_in_place(&mut image);
    image.save("3/goblin-skirmisher-2.png").unwrap();
}

pub fn goblin_skirmisher_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_goblins");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_body");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_armor_02");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_head_01");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_helmet_01");
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_goblin_weapon_04_named_01");
    flip_horizontal_in_place(&mut image);
    image.save("7/goblin-skirmisher-champion.png").unwrap();
}

pub fn goblin_shaman(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_goblins");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_body");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_02_armor_01");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_02_head_01");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_02_helmet_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_goblin_weapon_06");
    flip_horizontal_in_place(&mut image);
    image.save("3/goblin-shaman.png").unwrap();
}

pub fn goblin_overseer(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_goblins");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_quiver");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_body");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_03_armor_01");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_03_head_01");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_03_helmet_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_goblin_crossbow_01");
    flip_horizontal_in_place(&mut image);
    image.save("3/goblin-overseer.png").unwrap();
}

pub fn goblin_ambusher_1(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_goblins");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_quiver");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_body");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_04_armor_01");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_head_01");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_04_helmet_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_goblin_bow_01");
    flip_horizontal_in_place(&mut image);
    image.save("3/goblin-ambusher-1.png").unwrap();
}

pub fn goblin_ambusher_2(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_goblins");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_quiver");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_body");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_04_armor_01");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_head_01");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_04_helmet_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_goblin_bow_02");
    flip_horizontal_in_place(&mut image);
    image.save("3/goblin-ambusher-2.png").unwrap();
}

pub fn goblin_ambusher_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_goblins");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_quiver");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_body");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_04_armor_01");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_01_head_01");
    print_sprite(&mut image, &all, "entity_2", "bust_goblin_04_helmet_01");
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_goblin_bow_02_named_01");
    flip_horizontal_in_place(&mut image);
    image.save("7/goblin-ambusher-champion.png").unwrap();
}

pub fn goblin_wolfrider(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_goblins");
    print_sprite_offset(&mut image, &all, "entity_2", "bust_goblin_01_body", 8, 14);
    print_sprite_offset(&mut image, &all, "entity_2", "bust_goblin_01_armor_02", 8, 14);
    print_sprite_offset(&mut image, &all, "entity_2", "bust_goblin_01_head_01", 8, 14);
    print_sprite_offset(&mut image, &all, "entity_2", "bust_goblin_01_helmet_01", 8, 14);
    print_sprite_offset(&mut image, &all, "entity_2", "bust_wolf_01_body", 0, -20);
    print_sprite_offset(&mut image, &all, "entity_2", "bust_wolf_01_head", 0, -20);
    print_sprite_offset(&mut image, &all, "entity_2", "bust_wolf_02_armor_01", 0, -20);
    flip_horizontal_in_place(&mut image);
    print_sprite_offset(&mut image, &all, "entity_icons", "icon_goblin_weapon_03", -15, 15);
    flip_horizontal_in_place(&mut image);
    image.save("3/goblin-wolfrider.png").unwrap();
}

pub fn goblin_wolf(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_goblins");
    // print_sprite_offset(&mut image, &all, "entity_2", "bust_goblin_01_body", 8, 14);
    // print_sprite_offset(&mut image, &all, "entity_2", "bust_goblin_01_armor_02", 8, 14);
    // print_sprite_offset(&mut image, &all, "entity_2", "bust_goblin_01_head_01", 8, 14);
    // print_sprite_offset(&mut image, &all, "entity_2", "bust_goblin_01_helmet_01", 8, 14);
    print_sprite_offset(&mut image, &all, "entity_2", "bust_wolf_01_body", 0, -20);
    print_sprite_offset(&mut image, &all, "entity_2", "bust_wolf_01_head", 0, -20);
    print_sprite_offset(&mut image, &all, "entity_2", "bust_wolf_02_armor_01", 0, -20);
    flip_horizontal_in_place(&mut image);
    // print_sprite_offset(&mut image, &all, "entity_icons", "icon_goblin_weapon_03", -15, 15);
    flip_horizontal_in_place(&mut image);
    image.save("3/goblin-wolf.png").unwrap();
}

pub fn orc_young_1(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_orcs");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_01_body");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_01_armor_01");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_01_head_01");
    // print_sprite(&mut image, &all, "entity_2", "bust_orc_01_helmet_01");
    flip_horizontal_in_place(&mut image);
    // print_sprite(&mut image, &all, "entity_icons", "shield_orc_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_orc_weapon_07");
    flip_horizontal_in_place(&mut image);
    image.save("3/orc-young-1.png").unwrap();
}

pub fn orc_young_2(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_orcs");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_01_body");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_01_armor_03");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_01_head_01");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_01_helmet_02");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "shield_orc_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_orc_weapon_02");
    flip_horizontal_in_place(&mut image);
    image.save("3/orc-young-2.png").unwrap();
}

pub fn orc_berserk(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_orcs");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_02_body");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_02_armor_01");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_02_head_01");
    // print_sprite(&mut image, &all, "entity_2", "bust_orc_02_helmet_01");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_02_head_paint_03");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_orc_weapon_05");
    flip_horizontal_in_place(&mut image);
    image.save("3/orc-berserk.png").unwrap();
}

pub fn orc_warrior_1(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_orcs");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_03_body");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_03_armor_02");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_03_head_01");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_03_helmet_04");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "shield_orc_02");
    print_sprite(&mut image, &all, "entity_icons", "icon_orc_weapon_02");
    flip_horizontal_in_place(&mut image);
    image.save("3/orc-warrior-1.png").unwrap();
}

pub fn orc_warrior_2(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_orcs");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_03_body");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_03_armor_03");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_03_head_01");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_03_helmet_03");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "shield_orc_02");
    print_sprite(&mut image, &all, "entity_icons", "icon_orc_weapon_02");
    flip_horizontal_in_place(&mut image);
    image.save("3/orc-warrior-2.png").unwrap();
}

pub fn orc_warrior_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_orcs");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_03_body");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_03_armor_03");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_03_head_01");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_03_helmet_03");
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "shield_orc_02_named_03");
    print_sprite(&mut image, &all, "entity_icons", "icon_orc_weapon_02");
    flip_horizontal_in_place(&mut image);
    image.save("7/orc-warrior-champion.png").unwrap();
}

pub fn orc_warlord(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_orcs");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_04_body");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_04_armor_01");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_04_head_01");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_04_helmet_01");
    flip_horizontal_in_place(&mut image);
    print_sprite_offset(&mut image, &all, "entity_icons", "icon_orc_weapon_01", 8, 0);
    flip_horizontal_in_place(&mut image);
    image.save("3/orc-warlord.png").unwrap();
}

pub fn orc_warlord_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_2", "bust_base_orcs");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_04_body");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_04_armor_01");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_04_head_01");
    print_sprite(&mut image, &all, "entity_2", "bust_orc_04_helmet_01");
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite_offset(&mut image, &all, "entity_icons", "shield_orc_02_named_03", 5, 0);
    print_sprite_offset(&mut image, &all, "entity_icons", "icon_orc_weapon_02", 8, 0);
    flip_horizontal_in_place(&mut image);
    image.save("7/orc-warlord-champion.png").unwrap();
}