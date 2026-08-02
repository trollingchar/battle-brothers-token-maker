use crate::Effect::DarkenMuch;
use crate::print_sprite;
use imageproc::image::imageops::flip_horizontal_in_place;
use imageproc::image::RgbaImage;
use std::collections::HashMap;

pub fn brigand_thug(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_bandits");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_14");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "beard_grey_13");
    print_sprite(&mut image, &all, "entity_0", "beard_grey_13_top");
    print_sprite(&mut image, &all, "entity_icons", "shield_buckler_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_axe_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/brigand-thug.png").unwrap();
}

pub fn brigand_raider_1(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_bandits");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_22");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_43");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13_top");
    print_sprite(&mut image, &all, "entity_icons", "shield_round_00");
    print_sprite(&mut image, &all, "entity_icons", "icon_flail_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/brigand-raider-1.png").unwrap();
}

pub fn brigand_raider_2(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_bandits");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_22");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_43");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13_top");
    print_sprite(&mut image, &all, "entity_icons", "shield_kite_00");
    print_sprite(&mut image, &all, "entity_icons", "icon_flail_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/brigand-raider-2.png").unwrap();
}

pub fn brigand_wolf(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_bandits");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_22");
    print_sprite(&mut image, &all, "entity_0", "upgrade_01_back");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_43");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13_top");
    print_sprite(&mut image, &all, "entity_0", "upgrade_01_front");
    print_sprite(&mut image, &all, "entity_icons", "shield_kite_00");
    print_sprite(&mut image, &all, "entity_icons", "icon_flail_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/brigand-wolf.png").unwrap();
}

pub fn brigand_poacher(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_bandits");
    flip_horizontal_in_place(&mut image);
    // print_sprite(&mut image, &all, "entity_0", "bust_quiver_01");
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_18");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_45");
    // print_sprite(&mut image, &all, "entity_0", "beard_blonde_13_top");
    // print_sprite(&mut image, &all, "entity_icons", "icon_short_bow");
    print_sprite(&mut image, &all, "entity_icons", "icon_sling_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/brigand-poacher.png").unwrap();
}

pub fn brigand_marksman_1(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_bandits");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_quiver_01");
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_18");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_45");
    // print_sprite(&mut image, &all, "entity_0", "beard_blonde_13_top");
    print_sprite(&mut image, &all, "entity_icons", "icon_short_bow");
    flip_horizontal_in_place(&mut image);
    image.save("5/brigand-marksman-1.png").unwrap();
}

pub fn brigand_marksman_2(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_bandits");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_quiver_01");
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_19");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_36");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13_top");
    print_sprite(&mut image, &all, "entity_icons", "icon_crossbow_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/brigand-marksman-2.png").unwrap();
}

pub fn brigand_marauder(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_bandits");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_117");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "upgrade_28_back");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_250");
    print_sprite(&mut image, &all, "entity_icons", "icon_sword_exe_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/brigand-marauder.png").unwrap();
}

pub fn brigand_leader(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_bandits");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_84");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_125");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13_top");
    print_sprite(&mut image, &all, "entity_icons", "icon_sword_two_handed_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/brigand-leader.png").unwrap();
}

pub fn brigand_leader_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_bandits");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_84");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_53");
    print_sprite(&mut image, &all, "entity_0", "beard_blonde_13_top");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_sword_two_handed_02");
    flip_horizontal_in_place(&mut image);
    image.save("7/brigand-leader-champion.png").unwrap();
}

pub fn barbarian_thrall(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_5", "bust_base_wildmen_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_5", "warpaint_02_bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_5", "bust_body_91");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_5", "warpaint_02_head");
    print_sprite(&mut image, &all, "entity_0", "hair_red_08");
    print_sprite(&mut image, &all, "entity_icons", "shield_round_enemy_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_spear_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/barbarian-thrall.png").unwrap();
}

pub fn barbarian_reaver(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_5", "bust_base_wildmen_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    // print_sprite(&mut image, &all, "entity_5", "warpaint_02_bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_5", "bust_body_92");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_5", "tattoo_06_head");
    // print_sprite(&mut image, &all, "entity_0", "hair_red_08");
    print_sprite(&mut image, &all, "entity_5", "bust_helmet_190");
    print_sprite(&mut image, &all, "entity_icons", "icon_wildmen_06");
    flip_horizontal_in_place(&mut image);
    image.save("5/barbarian-reaver.png").unwrap();
}

pub fn barbarian_beastmaster(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_5", "bust_base_wildmen_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    // print_sprite(&mut image, &all, "entity_5", "warpaint_02_bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_5", "bust_body_92");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_5", "tattoo_04_head");
    // print_sprite(&mut image, &all, "entity_0", "hair_red_08");
    print_sprite(&mut image, &all, "entity_5", "bust_helmet_193");
    print_sprite(&mut image, &all, "entity_icons", "icon_wildmen_11");
    flip_horizontal_in_place(&mut image);
    image.save("5/barbarian-beastmaster.png").unwrap();
}

pub fn barbarian_drummer(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_5", "bust_base_wildmen_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_5", "tattoo_03_bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_5", "bust_body_91");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_5", "tattoo_04_head");
    // print_sprite(&mut image, &all, "entity_0", "hair_red_08");
    print_sprite(&mut image, &all, "entity_5", "bust_helmet_190");
    print_sprite(&mut image, &all, "entity_icons", "icon_wildmen_10");
    flip_horizontal_in_place(&mut image);
    image.save("5/barbarian-drummer.png").unwrap();
}

pub fn barbarian_chosen(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_5", "bust_base_wildmen_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    // print_sprite(&mut image, &all, "entity_5", "warpaint_02_bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_5", "bust_body_96");
    // print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    // print_sprite(&mut image, &all, "entity_5", "warpaint_02_head");
    // print_sprite(&mut image, &all, "entity_0", "hair_red_08");
    print_sprite(&mut image, &all, "entity_5", "bust_helmet_197");
    print_sprite(&mut image, &all, "entity_icons", "icon_wildmen_09");
    flip_horizontal_in_place(&mut image);
    image.save("5/barbarian-chosen.png").unwrap();
}

pub fn barbarian_chosen_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_5", "bust_base_wildmen_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    // print_sprite(&mut image, &all, "entity_5", "warpaint_02_bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_5", "bust_body_96");
    // print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    // print_sprite(&mut image, &all, "entity_5", "warpaint_02_head");
    // print_sprite(&mut image, &all, "entity_0", "hair_red_08");
    print_sprite(&mut image, &all, "entity_5", "bust_helmet_234");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_wildmen_09");
    flip_horizontal_in_place(&mut image);
    image.save("7/barbarian-chosen-champion.png").unwrap();
}

pub fn barbarian_king(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_5", "bust_base_wildmen_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    // print_sprite(&mut image, &all, "entity_5", "warpaint_02_bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_5", "bust_body_96");
    print_sprite(&mut image, &all, "entity_5", "upgrade_23_back");
    // print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    // print_sprite(&mut image, &all, "entity_5", "warpaint_02_head");
    // print_sprite(&mut image, &all, "entity_0", "hair_red_08");
    print_sprite(&mut image, &all, "entity_5", "bust_helmet_194");
    print_sprite(&mut image, &all, "entity_5", "upgrade_23_front");
    print_sprite(&mut image, &all, "entity_icons", "icon_wildmen_09");
    flip_horizontal_in_place(&mut image);
    image.save("5/barbarian-king.png").unwrap();
}

pub fn barbarian_king_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_5", "bust_base_wildmen_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    // print_sprite(&mut image, &all, "entity_5", "warpaint_02_bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_5", "bust_body_96");
    print_sprite(&mut image, &all, "entity_5", "upgrade_23_back");
    // print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    // print_sprite(&mut image, &all, "entity_5", "warpaint_02_head");
    // print_sprite(&mut image, &all, "entity_0", "hair_red_08");
    print_sprite(&mut image, &all, "entity_5", "bust_helmet_194");
    print_sprite(&mut image, &all, "entity_5", "upgrade_23_front");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_wildmen_07_named_01");
    flip_horizontal_in_place(&mut image);
    image.save("7/barbarian-king-champion.png").unwrap();
}

pub fn barbarian_madman(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_beasts");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    // print_sprite(&mut image, &all, "entity_5", "warpaint_02_bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_5", "bust_body_105");
    // print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    // print_sprite(&mut image, &all, "entity_5", "warpaint_02_head");
    // print_sprite(&mut image, &all, "entity_0", "hair_red_08");
    print_sprite(&mut image, &all, "entity_5", "bust_helmet_235");
    print_sprite(&mut image, &all, "entity_5", "bust_glowing_eyes");
    print_sprite(&mut image, &all, "entity_icons", "icon_wildmen_08_named_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/barbarian-madman.png").unwrap();
}

pub fn nomad_cutthroat(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_nomads");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_16");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_17");
    // print_sprite(&mut image, &all, "entity_icons", "shield_buckler_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_southern_short_sword_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/nomad-cutthroat.png").unwrap();
}

pub fn nomad_outlaw(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_nomads");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_13");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_20");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    print_sprite(&mut image, &all, "entity_icons", "shield_adarga_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_scimitar_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/nomad-outlaw.png").unwrap();
}

pub fn nomad_slinger(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_nomads");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_16");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_17");
    // print_sprite(&mut image, &all, "entity_icons", "shield_buckler_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_sling_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/nomad-slinger.png").unwrap();
}

pub fn nomad_archer(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_nomads");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_quiver_01");
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_16");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_19");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    // print_sprite(&mut image, &all, "entity_icons", "shield_buckler_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_composite_bow_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/nomad-archer.png").unwrap();
}

pub fn nomad_leader(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_nomads");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_01");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_21");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    print_sprite(&mut image, &all, "entity_icons", "shield_metal_round_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_heavy_southern_mace_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/nomad-leader.png").unwrap();
}

pub fn nomad_leader_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_nomads");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_named_01");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_21");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "shield_metal_round_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_heavy_southern_mace_01");
    flip_horizontal_in_place(&mut image);
    image.save("7/nomad-leader-champion.png").unwrap();
}

pub fn nomad_executioner(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_nomads");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_89");
    // print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_04");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    print_sprite(&mut image, &all, "entity_icons", "icon_two_handed_scimitar_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/nomad-executioner.png").unwrap();
}

pub fn nomad_executioner_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_nomads");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_89");
    // print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_04");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_two_handed_scimitar_01_named_01");
    flip_horizontal_in_place(&mut image);
    image.save("7/nomad-executioner-champion.png").unwrap();
}

pub fn blade_dancer(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_nomads");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_83");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_23");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    print_sprite(&mut image, &all, "entity_icons", "icon_swordlance_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/blade-dancer.png").unwrap();
}

pub fn blade_dancer_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_nomads");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_83");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_23");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_swordlance_01_named_02");
    flip_horizontal_in_place(&mut image);
    image.save("7/blade-dancer-champion.png").unwrap();
}

pub fn desert_stalker(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_nomads");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_quiver_01");
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_15");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_22");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    print_sprite(&mut image, &all, "entity_icons", "icon_war_bow");
    flip_horizontal_in_place(&mut image);
    image.save("5/desert-stalker.png").unwrap();
}

pub fn desert_stalker_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_nomads");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_quiver_01");
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_15");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_22");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_named_bow_03");
    flip_horizontal_in_place(&mut image);
    image.save("7/desert-stalker-champion.png").unwrap();
}

pub fn peasant(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_07");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "hair_blonde_02");
    print_sprite(&mut image, &all, "entity_icons", "icon_club_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/peasant.png").unwrap();
}

pub fn firstborn(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_07");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "hair_blonde_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/firstborn.png").unwrap();
}

pub fn envoy(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_07");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "hair_blonde_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/envoy.png").unwrap();
}

pub fn citizen(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_southern");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_12");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    crate::print_sprite_effect(&mut image, &all, "entity_0", "hair_brown_southern_01", DarkenMuch);
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    print_sprite(&mut image, &all, "entity_icons", "icon_club_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/citizen.png").unwrap();
}

pub fn militia(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_13");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "hair_blonde_02");
    print_sprite(&mut image, &all, "entity_0", "bust_militia_band_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_sword_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/militia.png").unwrap();
}

pub fn militia_marksman(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_quiver_01");
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_02");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    // print_sprite(&mut image, &all, "entity_0", "hair_blonde_02");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_21");
    print_sprite(&mut image, &all, "entity_0", "bust_militia_band_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_short_bow");
    flip_horizontal_in_place(&mut image);
    image.save("5/militia-marksman.png").unwrap();
}

pub fn militia_veteran(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    // let mut image = RgbaImage::new(150, 200);
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_15");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    // print_sprite(&mut image, &all, "entity_0", "hair_blonde_02");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_21");
    print_sprite(&mut image, &all, "entity_0", "bust_militia_band_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_axe_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/militia-veteran.png").unwrap();
}

pub fn militia_captain(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_26");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_08");
    print_sprite(&mut image, &all, "entity_0", "beard_grey_02");
    print_sprite(&mut image, &all, "entity_0", "bust_militia_band_02");
    print_sprite(&mut image, &all, "entity_icons", "shield_round_02");
    print_sprite(&mut image, &all, "entity_icons", "icon_cleaver_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/militia-captain.png").unwrap();
}

pub fn footman(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_28");
    print_sprite(&mut image, &all, "entity_3", "surcoat_01");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_08");
    print_sprite(&mut image, &all, "entity_0", "beard_black_10");
    print_sprite(&mut image, &all, "entity_icons", "faction_shield_heater_01_02");
    print_sprite(&mut image, &all, "entity_icons", "icon_sword_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/footman.png").unwrap();
}

pub fn billman(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_15");
    print_sprite(&mut image, &all, "entity_3", "surcoat_01");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_22");
    print_sprite(&mut image, &all, "entity_0", "beard_black_10");
    print_sprite(&mut image, &all, "entity_icons", "icon_bill_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/billman.png").unwrap();
}

pub fn arbalester(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_quiver_01");
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_15");
    print_sprite(&mut image, &all, "entity_3", "surcoat_01");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_22");
    print_sprite(&mut image, &all, "entity_0", "beard_black_10");
    print_sprite(&mut image, &all, "entity_icons", "icon_crossbow_03");
    flip_horizontal_in_place(&mut image);
    image.save("5/arbalester.png").unwrap();
}

pub fn bannerman(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 300);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_28");
    print_sprite(&mut image, &all, "entity_3", "surcoat_01");
    print_sprite(&mut image, &all, "entity_icons", "faction_banner_01");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_09");
    print_sprite(&mut image, &all, "entity_0", "beard_black_10");
    flip_horizontal_in_place(&mut image);
    image.save("5/bannerman.png").unwrap();
}

pub fn man_at_arms(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_35");
    print_sprite(&mut image, &all, "entity_3", "surcoat_01");
    print_sprite(&mut image, &all, "entity_0", "upgrade_10_back");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "faction_helmet_3_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_pollaxe_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/man-at-arms.png").unwrap();
}

pub fn sergeant(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_35");
    print_sprite(&mut image, &all, "entity_3", "surcoat_01");
    print_sprite(&mut image, &all, "entity_0", "sergeant_trophy");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "beard_grey_02");
    print_sprite(&mut image, &all, "entity_0", "permanent_injury_04");
    print_sprite(&mut image, &all, "entity_icons", "icon_axe_03");
    flip_horizontal_in_place(&mut image);
    image.save("5/sergeant.png").unwrap();
}

pub fn zweihander(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_28");
    print_sprite(&mut image, &all, "entity_3", "surcoat_01");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_3", "faction_helmet_2_01");
    print_sprite(&mut image, &all, "entity_0", "beard_black_10");
    print_sprite(&mut image, &all, "entity_icons", "icon_sword_two_handed_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/zweihander.png").unwrap();
}

pub fn knight(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_38");
    print_sprite(&mut image, &all, "entity_3", "surcoat_01");
    print_sprite(&mut image, &all, "entity_0", "upgrade_10_back");
    print_sprite(&mut image, &all, "entity_3", "faction_helmet_01");
    print_sprite(&mut image, &all, "entity_icons", "faction_shield_heater_01_02");
    print_sprite(&mut image, &all, "entity_icons", "icon_sword_03");
    flip_horizontal_in_place(&mut image);
    image.save("5/knight.png").unwrap();
}

pub fn knight_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_38");
    print_sprite(&mut image, &all, "entity_3", "surcoat_01");
    print_sprite(&mut image, &all, "entity_0", "upgrade_10_back");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_264");
    print_sprite(&mut image, &all, "entity_0", "beard_black_10");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "faction_shield_heater_01_02");
    print_sprite(&mut image, &all, "entity_icons", "icon_sword_03");
    flip_horizontal_in_place(&mut image);
    image.save("7/knight-champion.png").unwrap();
}

pub fn indebted(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_southern");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_0", "scar_02_bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    print_sprite(&mut image, &all, "entity_0", "beard_grey_southern_02");
    print_sprite(&mut image, &all, "entity_0", "hair_grey_southern_01");
    print_sprite(&mut image, &all, "entity_0", "beard_grey_southern_02_top");
    print_sprite(&mut image, &all, "entity_icons", "icon_cleaver_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/indebted.png").unwrap();
}

pub fn conscript(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_southern");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_05");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_02");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    print_sprite(&mut image, &all, "entity_icons", "shield_adarga_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_firelance_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/conscript.png").unwrap();
}

pub fn conscript_pike(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_southern");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_05");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_07");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    print_sprite(&mut image, &all, "entity_icons", "icon_swordlance_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/conscript-pike.png").unwrap();
}

pub fn gunner(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(200, 250);
    print_sprite(&mut image, &all, "entity_6", "bust_base_southern");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_06");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_09");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    print_sprite(&mut image, &all, "entity_icons", "icon_handgonne_01_loaded");
    flip_horizontal_in_place(&mut image);
    image.save("5/gunner.png").unwrap();
}

pub fn engineer(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_southern");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_06");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_06");
    crate::print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    flip_horizontal_in_place(&mut image);
    image.save("5/engineer.png").unwrap();
}

pub fn officer(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_southern");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_07");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_03");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    print_sprite(&mut image, &all, "entity_icons", "shield_metal_round_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_scimitar_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/officer.png").unwrap();
}

pub fn officer_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_southern");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_named_01");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_03");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "shield_metal_round_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_scimitar_01");
    flip_horizontal_in_place(&mut image);
    image.save("7/officer-champion.png").unwrap();
}

pub fn assassin(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_southern");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_03");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_11");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    print_sprite(&mut image, &all, "entity_icons", "icon_qatal_dagger");
    flip_horizontal_in_place(&mut image);
    image.save("5/assassin.png").unwrap();
}

pub fn gladiator(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_southern");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_11");
    // print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_14");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "upgrade_24_front");
    // print_sprite(&mut image, &all, "entity_icons", "shield_adarga_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_bardiche_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/gladiator.png").unwrap();
}

pub fn gladiator_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_6", "bust_base_southern");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_southern_00");
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_11");
    print_sprite(&mut image, &all, "entity_0", "bust_head_southern_01");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_named_01");
    // print_sprite_effect(&mut image, &all, "entity_0", "beard_brown_southern_02_top", DarkenMuch);
    print_sprite(&mut image, &all, "entity_6", "upgrade_24_front");
    // print_sprite(&mut image, &all, "entity_icons", "shield_adarga_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_bardiche_01");
    flip_horizontal_in_place(&mut image);
    image.save("7/gladiator-champion.png").unwrap();
}

pub fn mercenary_1(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_24");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_120");
    print_sprite(&mut image, &all, "entity_icons", "shield_heater_07");
    print_sprite(&mut image, &all, "entity_icons", "icon_axe_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/mercenary-1.png").unwrap();
}

pub fn mercenary_2(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_84");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_120");
    print_sprite(&mut image, &all, "entity_icons", "icon_bardiche_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/mercenary-2.png").unwrap();
}

pub fn mercenary_marksman(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_quiver_01");
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_24");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_42");
    print_sprite(&mut image, &all, "entity_icons", "icon_hunting_bow");
    flip_horizontal_in_place(&mut image);
    image.save("5/mercenary-marksman.png").unwrap();
}

pub fn bounty_hunter(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_25");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_10");
    print_sprite(&mut image, &all, "entity_icons", "icon_throwing_net");
    print_sprite(&mut image, &all, "entity_icons", "icon_sword_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/bounty-hunter.png").unwrap();
}

pub fn bounty_hunter_marksman(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_quiver_01");
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_26");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_36");
    print_sprite(&mut image, &all, "entity_icons", "icon_hunting_bow");
    flip_horizontal_in_place(&mut image);
    image.save("5/bounty-hunter-marksman.png").unwrap();
}

pub fn cultist(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_106");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_236");
    print_sprite(&mut image, &all, "entity_icons", "icon_sax_01");
    flip_horizontal_in_place(&mut image);
    image.save("5/cultist.png").unwrap();
}

pub fn oathbringer(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_7", "bust_body_109");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_7", "bust_helmet_239");
    print_sprite(&mut image, &all, "entity_icons", "icon_mace_two_handed_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/oathbringer.png").unwrap();
}

pub fn oathbringer_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_7", "bust_body_109");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_7", "bust_helmet_239");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_mace_two_handed_02_named_01");
    flip_horizontal_in_place(&mut image);
    image.save("7/oathbringer-champion.png").unwrap();
}

pub fn swordmaster(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_28");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_39");
    print_sprite(&mut image, &all, "entity_0", "beard_grey_10");
    print_sprite(&mut image, &all, "entity_icons", "icon_sword_03");
    flip_horizontal_in_place(&mut image);
    image.save("5/swordmaster.png").unwrap();
}

pub fn swordmaster_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_28");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_39");
    print_sprite(&mut image, &all, "entity_0", "beard_grey_10");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_named_sword_05");
    flip_horizontal_in_place(&mut image);
    image.save("7/swordmaster-champion.png").unwrap();
}

pub fn master_archer(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_quiver_01");
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_25");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "hair_red_20");
    print_sprite(&mut image, &all, "entity_icons", "icon_war_bow");
    flip_horizontal_in_place(&mut image);
    image.save("5/master-archer.png").unwrap();
}

pub fn master_archer_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_militia");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_quiver_01");
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_25");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "hair_red_20");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_named_bow_03");
    flip_horizontal_in_place(&mut image);
    image.save("7/master-archer-champion.png").unwrap();
}

pub fn hedge_knight(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_38");
    // print_sprite(&mut image, &all, "entity_3", "surcoat_01");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_18");
    // print_sprite(&mut image, &all, "entity_0", "beard_black_10");
    // print_sprite(&mut image, &all, "entity_icons", "faction_shield_heater_01_02");
    print_sprite(&mut image, &all, "entity_icons", "icon_mace_two_handed_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/hedge-knight.png").unwrap();
}

pub fn hedge_knight_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_military");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_38");
    // print_sprite(&mut image, &all, "entity_3", "surcoat_01");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_18");
    // print_sprite(&mut image, &all, "entity_0", "beard_black_10");
    // print_sprite(&mut image, &all, "entity_icons", "faction_shield_heater_01_02");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_mace_two_handed_02_named_01");
    flip_horizontal_in_place(&mut image);
    image.save("7/hedge-knight-champion.png").unwrap();
}

pub fn caravan_hand(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_caravan");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_13");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "beard_brown_04");
    print_sprite(&mut image, &all, "entity_0", "hair_brown_15");
    print_sprite(&mut image, &all, "entity_icons", "icon_mace_02");
    flip_horizontal_in_place(&mut image);
    image.save("5/caravan-hand.png").unwrap();
}

pub fn caravan_guard(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_caravan");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_0", "bust_body_25");
    print_sprite(&mut image, &all, "entity_0", "bust_head_01");
    print_sprite(&mut image, &all, "entity_0", "beard_brown_04");
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_21");
    print_sprite(&mut image, &all, "entity_icons", "shield_round_00");
    print_sprite(&mut image, &all, "entity_icons", "icon_sword_04");
    flip_horizontal_in_place(&mut image);
    image.save("5/caravan-guard.png").unwrap();
}

// pub fn meme_guy(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
//     let mut image = RgbaImage::new(150, 200);
//     print_sprite(&mut image, &all, "entity_0", "bust_base_player");
//     print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
//     print_sprite(&mut image, &all, "entity_0", "bust_body_23");
//     print_sprite(&mut image, &all, "entity_0", "bust_head_10");
//     print_sprite(&mut image, &all, "entity_0", "beard_grey_02");
//     print_sprite(&mut image, &all, "entity_0", "bust_helmet_08");
//     // flip_horizontal_in_place(&mut image);
//     // print_sprite_offset(&mut image, &all, "entity_2", "bust_orc_04_helmet_01", 11, -8);
//     // flip_horizontal_in_place(&mut image);
//     // print_sprite(&mut image, &all, "entity_icons", "shield_round_00");
//     print_sprite(&mut image, &all, "entity_icons", "icon_sword_02");
//     image.save("1/meme-guy.png").unwrap();
// }