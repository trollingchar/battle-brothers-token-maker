use std::collections::HashMap;
use imageproc::image::RgbaImage;
use imageproc::image::imageops::flip_horizontal_in_place;
use crate::Effect::{Darken, Undead};
use crate::{print_sprite, print_sprite_effect, print_sprite_offset};

pub fn ghost(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    print_sprite_offset(&mut image, &all, "entity_0", "bust_ghost_01", -1, 1);
    print_sprite_offset(&mut image, &all, "entity_0", "bust_ghost_01", 1, -1);
    print_sprite(&mut image, &all, "entity_0", "bust_ghost_fog_02");
    image.save("4/ghost.png").unwrap();
}

pub fn ghost_boss(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    print_sprite_offset(&mut image, &all, "entity_1", "bust_ghost_knight_body_02", -1, 1);
    print_sprite_offset(&mut image, &all, "entity_1", "bust_ghost_knight_body_02", 1, -1);
    print_sprite(&mut image, &all, "entity_0", "bust_ghost_fog_02");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_sword_legendary_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/ghost-boss.png").unwrap();
}

pub fn ghost_lorekeeper(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    print_sprite_offset(&mut image, &all, "entity_1", "bust_lich_aura_01", -1, 1);
    print_sprite_offset(&mut image, &all, "entity_1", "bust_lich_aura_01", 1, -1);
    print_sprite(&mut image, &all, "entity_0", "bust_ghost_fog_02");
    image.save("4/ghost-lorekeeper.png").unwrap();
}

pub fn zombie(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite_effect(&mut image, &all, "entity_0", "bust_naked_body_00", Undead);
    print_sprite(&mut image, &all, "entity_0", "bust_body_07_damaged");
    print_sprite_effect(&mut image, &all, "entity_0", "bust_head_01", Undead);
    print_sprite_effect(&mut image, &all, "entity_0", "zombify_01", Darken);
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    print_sprite_effect(&mut image, &all, "entity_1", "hair_grey_zombie_03", Darken);
    flip_horizontal_in_place(&mut image);
    image.save("4/zombie.png").unwrap();
}

pub fn zombie_armored(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite_effect(&mut image, &all, "entity_0", "bust_naked_body_00", Undead);
    print_sprite(&mut image, &all, "entity_0", "bust_body_26_damaged");
    print_sprite_effect(&mut image, &all, "entity_0", "bust_head_01", Undead);
    print_sprite_effect(&mut image, &all, "entity_0", "zombify_01", Darken);
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite_effect(&mut image, &all, "entity_1", "hair_grey_zombie_03", Darken);
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_21_damaged");
    print_sprite(&mut image, &all, "entity_icons", "icon_sax_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/zombie-armored.png").unwrap();
}

pub fn zombie_player(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite_effect(&mut image, &all, "entity_0", "bust_naked_body_00", Undead);
    print_sprite(&mut image, &all, "entity_0", "bust_body_22_damaged");
    print_sprite_effect(&mut image, &all, "entity_0", "bust_head_01", Undead);
    print_sprite_effect(&mut image, &all, "entity_0", "zombify_01", Darken);
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite_effect(&mut image, &all, "entity_1", "hair_grey_zombie_03", Darken);
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_30_damaged");
    print_sprite(&mut image, &all, "entity_icons", "icon_pike_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/zombie-player.png").unwrap();
}

pub fn zombie_armored_shield(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite_effect(&mut image, &all, "entity_0", "bust_naked_body_00", Undead);
    print_sprite(&mut image, &all, "entity_0", "bust_body_26_damaged");
    print_sprite_effect(&mut image, &all, "entity_0", "bust_head_01", Undead);
    print_sprite_effect(&mut image, &all, "entity_0", "zombify_01", Darken);
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite_effect(&mut image, &all, "entity_1", "hair_grey_zombie_03", Darken);
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_21_damaged");
    print_sprite(&mut image, &all, "entity_icons", "shield_round_enemy_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_sax_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/zombie-armored-shield.png").unwrap();
}

pub fn zombie_nomad(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite_effect(&mut image, &all, "entity_0", "bust_naked_body_00", Undead);
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_13_damaged");
    print_sprite_effect(&mut image, &all, "entity_0", "bust_head_01", Undead);
    print_sprite_effect(&mut image, &all, "entity_0", "zombify_01", Darken);
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite_effect(&mut image, &all, "entity_1", "hair_grey_zombie_03", Darken);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_20_damaged");
    print_sprite(&mut image, &all, "entity_icons", "shield_adarga_01_damaged");
    print_sprite(&mut image, &all, "entity_icons", "icon_scimitar_02");
    flip_horizontal_in_place(&mut image);
    image.save("4/zombie-nomad.png").unwrap();
}

pub fn zombie_nomad_elite(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite_effect(&mut image, &all, "entity_0", "bust_naked_body_00", Undead);
    print_sprite(&mut image, &all, "entity_6", "bust_body_southern_13");
    print_sprite_effect(&mut image, &all, "entity_0", "bust_head_01", Undead);
    print_sprite_effect(&mut image, &all, "entity_0", "zombify_01", Darken);
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite_effect(&mut image, &all, "entity_1", "hair_grey_zombie_03", Darken);
    print_sprite(&mut image, &all, "entity_6", "bust_helmet_southern_17");
    print_sprite(&mut image, &all, "entity_icons", "icon_two_handed_scimitar_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/zombie-nomad-elite.png").unwrap();
}

pub fn zombie_knight(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite_effect(&mut image, &all, "entity_0", "bust_naked_body_00", Undead);
    print_sprite(&mut image, &all, "entity_1", "bust_body_55_damaged");
    print_sprite_effect(&mut image, &all, "entity_0", "bust_head_01", Undead);
    print_sprite_effect(&mut image, &all, "entity_0", "zombify_01", Darken);
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite_effect(&mut image, &all, "entity_1", "hair_grey_zombie_03", Darken);
    print_sprite(&mut image, &all, "entity_1", "bust_helmet_55_damaged");
    print_sprite(&mut image, &all, "entity_icons", "shield_zombie_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_cleaver_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/zombie-knight.png").unwrap();
}

pub fn zombie_knight_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite_effect(&mut image, &all, "entity_0", "bust_naked_body_00", Undead);
    print_sprite(&mut image, &all, "entity_1", "bust_body_55_damaged");
    print_sprite_effect(&mut image, &all, "entity_0", "bust_head_01", Undead);
    print_sprite_effect(&mut image, &all, "entity_0", "zombify_01", Darken);
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite_effect(&mut image, &all, "entity_1", "hair_grey_zombie_03", Darken);
    print_sprite(&mut image, &all, "entity_1", "bust_helmet_55_damaged");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "shield_zombie_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_named_cleaver_03");
    flip_horizontal_in_place(&mut image);
    image.save("7/zombie-knight-champion.png").unwrap();
}

pub fn zombie_boss(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    // print_sprite_effect(&mut image, &all, "entity_0", "bust_naked_body_00", Undead);
    print_sprite(&mut image, &all, "entity_1", "bust_ghost_knight_body_01");
    // print_sprite_effect(&mut image, &all, "entity_0", "bust_head_01", Undead);
    // print_sprite_effect(&mut image, &all, "entity_0", "zombify_01", Darken);
    print_sprite(&mut image, &all, "entity_1", "bust_ghost_knight_01_head_01");
    // print_sprite(&mut image, &all, "entity_icons", "shield_zombie_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_sword_legendary_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/zombie-boss.png").unwrap();
}

pub fn necromancer(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_1", "bust_body_61");
    print_sprite(&mut image, &all, "entity_1", "bust_head_necro_01");
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite_effect(&mut image, &all, "entity_1", "hair_grey_zombie_03", Darken);
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_23");
    print_sprite(&mut image, &all, "entity_icons", "icon_dagger_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/necromancer.png").unwrap();
}

pub fn necromancer_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_1", "bust_body_61");
    print_sprite(&mut image, &all, "entity_1", "bust_head_necro_01");
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite_effect(&mut image, &all, "entity_1", "hair_grey_zombie_03", Darken);
    print_sprite(&mut image, &all, "entity_0", "bust_helmet_23");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_qatal_dagger_named_01");
    flip_horizontal_in_place(&mut image);
    image.save("7/necromancer-champion.png").unwrap();
}

pub fn skeleton_1(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_body_01");
    print_sprite(&mut image, &all, "entity_1", "bust_body_76");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_head");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_face_01");
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite(&mut image, &all, "entity_1", "hair_grey_zombie_05");
    print_sprite(&mut image, &all, "entity_1", "bust_helmet_64");
    print_sprite(&mut image, &all, "entity_icons", "shield_auxiliary_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_ancient_sword_02");
    flip_horizontal_in_place(&mut image);
    image.save("4/skeleton-1.png").unwrap();
}

pub fn skeleton_2(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_body_01");
    print_sprite(&mut image, &all, "entity_1", "bust_body_63");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_head");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_face_01");
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite(&mut image, &all, "entity_1", "hair_grey_zombie_05");
    print_sprite(&mut image, &all, "entity_1", "bust_helmet_66");
    print_sprite(&mut image, &all, "entity_icons", "shield_coffin_01");
    print_sprite(&mut image, &all, "entity_icons", "icon_ancient_sword_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/skeleton-2.png").unwrap();
}

pub fn skeleton_2_pike(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_body_01");
    print_sprite(&mut image, &all, "entity_1", "bust_body_63");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_head");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_face_01");
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite(&mut image, &all, "entity_1", "hair_grey_zombie_05");
    print_sprite(&mut image, &all, "entity_1", "bust_helmet_66");
    print_sprite(&mut image, &all, "entity_icons", "icon_bladed_pike_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/skeleton-2-pike.png").unwrap();
}

pub fn skeleton_3(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_body_01");
    print_sprite(&mut image, &all, "entity_1", "bust_body_67");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_head");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_face_01");
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite(&mut image, &all, "entity_1", "hair_grey_zombie_05");
    print_sprite(&mut image, &all, "entity_1", "bust_helmet_73");
    print_sprite(&mut image, &all, "entity_icons", "icon_rhomphaia_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/skeleton-3.png").unwrap();
}

pub fn skeleton_champion(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_body_01");
    print_sprite(&mut image, &all, "entity_1", "bust_body_67");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_head");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_face_01");
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite(&mut image, &all, "entity_1", "hair_grey_zombie_05");
    print_sprite(&mut image, &all, "entity_1", "bust_helmet_73");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_miniboss");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_warscythe_named_01");
    flip_horizontal_in_place(&mut image);
    image.save("7/skeleton-champion.png").unwrap();
}

pub fn skeleton_3_pike(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_body_01");
    print_sprite(&mut image, &all, "entity_1", "bust_body_67");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_head");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_face_01");
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite(&mut image, &all, "entity_1", "hair_grey_zombie_05");
    print_sprite(&mut image, &all, "entity_1", "bust_helmet_73");
    print_sprite(&mut image, &all, "entity_icons", "icon_bladed_pike_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/skeleton-3-pike.png").unwrap();
}

pub fn skeleton_priest(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_body_02");
    print_sprite(&mut image, &all, "entity_1", "bust_body_72");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_head");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_face_01");
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    print_sprite(&mut image, &all, "entity_1", "hair_grey_zombie_01");
    print_sprite(&mut image, &all, "entity_1", "bust_helmet_81");
    flip_horizontal_in_place(&mut image);
    image.save("4/skeleton-priest.png").unwrap();
}

pub fn savant_1(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_body_04");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_detail_01");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_head_04");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_head_detail_01");
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    print_sprite_effect(&mut image, &all, "entity_1", "hair_grey_zombie_03", Darken);
    print_sprite(&mut image, &all, "entity_icons", "icon_khopesh_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/savant-1.png").unwrap();
}

pub fn savant_2(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_body_05");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_detail_01");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_head_05");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_head_detail_01");
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    print_sprite_effect(&mut image, &all, "entity_1", "hair_grey_zombie_03", Darken);
    print_sprite(&mut image, &all, "entity_icons", "icon_khopesh_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/savant-2.png").unwrap();
}

pub fn lorekeeper(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_body_02");
    print_sprite(&mut image, &all, "entity_1", "bust_body_skeleton_80");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_head");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_face_03");
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    // print_sprite(&mut image, &all, "entity_1", "hair_grey_zombie_01");
    print_sprite(&mut image, &all, "entity_1", "bust_helmet_skeleton_82");
    print_sprite(&mut image, &all, "entity_icons", "icon_necronomicon");
    flip_horizontal_in_place(&mut image);
    image.save("4/lorekeeper.png").unwrap();
}

pub fn emperor(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_body_01");
    print_sprite(&mut image, &all, "entity_0", "bust_body_80");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_head");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_face_01");
    // print_sprite(&mut image, &all, "entity_1", "beard_grey_zombie_01");
    print_sprite_effect(&mut image, &all, "entity_1", "hair_grey_zombie_05", Darken);
    print_sprite(&mut image, &all, "entity_1", "bust_helmet_153");
    print_sprite(&mut image, &all, "entity_icons", "icon_crypt_cleaver_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/emperor.png").unwrap();
}

pub fn flying_skull(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_flying_head_01");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_flying_head_flames1");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_flying_head_flames3");
    print_sprite(&mut image, &all, "entity_1", "bust_skeleton_flying_head_glow");
    flip_horizontal_in_place(&mut image);
    image.save("4/flying-skull.png").unwrap();
}

pub fn flesh_golem(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    print_sprite(&mut image, &all, "entity_8", "bust_flesh_golem_body_01");
    print_sprite(&mut image, &all, "entity_8", "bust_flesh_golem_armor_01");
    print_sprite(&mut image, &all, "entity_8", "bust_flesh_golem_head_02");
    print_sprite(&mut image, &all, "entity_8", "bust_flesh_golem_helmet_01");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_icons", "icon_dual_mace_hammer_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/flesh-golem.png").unwrap();
}

pub fn flesh_golem_big(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    print_sprite(&mut image, &all, "entity_8", "bust_greater_flesh_golem_body_03");
    print_sprite(&mut image, &all, "entity_8", "bust_greater_flesh_golem_armor_03");
    print_sprite(&mut image, &all, "entity_8", "bust_greater_flesh_golem_head_03");
    print_sprite(&mut image, &all, "entity_8", "bust_greater_flesh_golem_helmet_03");
    image.save("4/flesh-golem-big.png").unwrap();
}

pub fn fault_finder(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_8", "bust_body_115");
    print_sprite(&mut image, &all, "entity_1", "bust_head_necro_01");
    print_sprite(&mut image, &all, "entity_8", "bust_helmet_245");
    print_sprite(&mut image, &all, "entity_icons", "icon_cleaver_02");
    flip_horizontal_in_place(&mut image);
    image.save("4/fault-finder.png").unwrap();
}

pub fn diviner(all: &HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(200, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_undead");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_0", "bust_naked_body_00");
    print_sprite(&mut image, &all, "entity_8", "bust_body_114");
    print_sprite(&mut image, &all, "entity_1", "bust_head_necro_01");
    print_sprite(&mut image, &all, "entity_8", "bust_helmet_243");
    print_sprite(&mut image, &all, "entity_icons", "icon_miasma_flail_01");
    flip_horizontal_in_place(&mut image);
    image.save("4/diviner.png").unwrap();
}