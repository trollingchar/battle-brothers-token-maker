use crate::beasts::{alp, direwolf, direwolf_frenzied, ghoul_1, ghoul_2, ghoul_3, ghoul_4, hexe, hyena, hyena_frenzied, ifrit_1, ifrit_2, ifrit_3, ijirok, kraken, kraken_tentacle_1, kraken_tentacle_2, lindwurm, lindwurm_tail, schrat, schrat_mini, snake, spider, unhold, unhold_armored, unhold_bog, unhold_frost, unhold_frost_armored};
use crate::greenskins::{goblin_ambusher_1, goblin_ambusher_2, goblin_ambusher_champion, goblin_overseer, goblin_shaman, goblin_skirmisher_1, goblin_skirmisher_2, goblin_skirmisher_champion, goblin_wolf, goblin_wolfrider, orc_berserk, orc_warlord, orc_warlord_champion, orc_warrior_1, orc_warrior_2, orc_warrior_champion, orc_young_1, orc_young_2};
use crate::humans::{arbalester, assassin, bannerman, barbarian_beastmaster, barbarian_chosen, barbarian_chosen_champion, barbarian_drummer, barbarian_king, barbarian_king_champion, barbarian_madman, barbarian_reaver, barbarian_thrall, billman, blade_dancer, blade_dancer_champion, bounty_hunter, bounty_hunter_marksman, brigand_leader, brigand_leader_champion, brigand_marauder, brigand_marksman_1, brigand_marksman_2, brigand_poacher, brigand_raider_1, brigand_raider_2, brigand_thug, brigand_wolf, caravan_guard, caravan_hand, citizen, conscript, conscript_pike, cultist, desert_stalker, desert_stalker_champion, engineer, envoy, firstborn, footman, gladiator, gladiator_champion, gunner, hedge_knight, hedge_knight_champion, indebted, knight, knight_champion, man_at_arms, master_archer, master_archer_champion, mercenary_1, mercenary_2, mercenary_marksman, militia, militia_captain, militia_marksman, militia_veteran, nomad_archer, nomad_cutthroat, nomad_executioner, nomad_executioner_champion, nomad_leader, nomad_leader_champion, nomad_outlaw, nomad_slinger, oathbringer, oathbringer_champion, officer, officer_champion, peasant, sergeant, swordmaster, swordmaster_champion, zweihander};
use crate::undead::{diviner, emperor, fault_finder, flesh_golem, flesh_golem_big, flying_skull, ghost, ghost_boss, ghost_lorekeeper, lorekeeper, necromancer, necromancer_champion, savant_1, savant_2, skeleton_1, skeleton_2, skeleton_2_pike, skeleton_3, skeleton_3_pike, skeleton_champion, skeleton_priest, zombie, zombie_armored, zombie_armored_shield, zombie_boss, zombie_knight, zombie_knight_champion, zombie_nomad, zombie_nomad_elite, zombie_player};
use imageproc::image::imageops::{flip_horizontal_in_place, overlay, resize, FilterType};
use imageproc::image::{GenericImage, GenericImageView, Rgba, RgbaImage};
use imageproc::utils::load_image_or_panic;
use roxmltree::Document;
use std::collections::HashMap;
use std::fmt::Debug;
use std::fs::read_to_string;
use std::path::Path;
use Effect::{Darken, DarkenMuch, Undead};

mod beasts;
mod greenskins;
mod undead;
mod humans;
//  file structure is:
//      <brush>
//          <sprite>
//              <frame> (rarely)


enum Effect {
    Undead,
    Darken,
    DarkenMuch,
    Small,
}


fn inspect<T: Debug>(t: T) -> T { println!("{:?}", t); t }


fn parse_xml(all: &mut HashMap<String, HashMap<String, HashMap<String, String>>>, folder_name: &str) {
    let path = Path::new("/home/trollingchar/misc/bbmodkit/data3/brushes/").join(folder_name).join("metadata.xml");
    let text = read_to_string(path).unwrap();
    let doc = Document::parse(text.as_str()).unwrap();

    all.insert(folder_name.to_owned(), HashMap::new());
    let mut folder = all.get_mut(folder_name).unwrap();

    for element in doc.descendants().filter(|n| n.is_element() && n.tag_name() == "sprite".into()) {
        folder.insert(element.attribute("id").unwrap().to_owned(), HashMap::new());
        let mut sprite = folder.get_mut(element.attribute("id").unwrap()).unwrap();

        for attribute in element.attributes() {
            sprite.insert(
                attribute.name().to_owned(),
                if attribute.name() == "img" { attribute.value().replace("\\", "/") }
                else                         { attribute.value().to_owned() }
            );
        }
    }
}


fn print_sprite(image: &mut RgbaImage, all: &HashMap<String, HashMap<String, HashMap<String, String>>>, a: &str, b: &str) {
    print_sprite_actual(image, all, a, b, 0, 0, None);
}


fn print_sprite_effect(image: &mut RgbaImage, all: &HashMap<String, HashMap<String, HashMap<String, String>>>, a: &str, b: &str, effect: Effect) {
    print_sprite_actual(image, all, a, b, 0, 0, Some(effect));
}


fn print_sprite_offset(image: &mut RgbaImage, all: &HashMap<String, HashMap<String, HashMap<String, String>>>, a: &str, b: &str, x: i64, y: i64) {
    print_sprite_actual(image, all, a, b, x, y, None);
}


fn print_sprite_actual(image: &mut RgbaImage, all: &HashMap<String, HashMap<String, HashMap<String, String>>>, a: &str, b: &str, x: i64, y: i64, effect: Option<Effect>) {
    let sprite = all.get(a).unwrap().get(b).unwrap();
    let path = Path::new("/home/trollingchar/misc/bbmodkit/data3/brushes/").join(a).join(sprite.get("img").unwrap());
    let mut imag2 = load_image_or_panic(path);
    match effect {
        Some(Undead) => {
            for x in 0..imag2.width() {
                for y in 0..imag2.height() {
                    let Rgba([mut r, mut g, mut b, a]) = imag2.get_pixel(x, y);
                    let mut rf = r as f64 * 193.0 / 255.0;
                    let mut gf = g as f64 * 221.0 / 255.0;
                    let mut bf = b as f64 * 170.0 / 255.0;
                    let grayf = (rf + gf + bf) / 3.0;
                    // 50% desaturate
                    rf = (rf + grayf) * 0.5;
                    gf = (gf + grayf) * 0.5;
                    bf = (bf + grayf) * 0.5;
                    rf *= 0.9;
                    gf *= 0.9;
                    bf *= 0.9;
                    r = rf as u8;
                    g = gf as u8;
                    b = bf as u8;
                    imag2.put_pixel(x, y, Rgba([r, g, b, a]));
                }
            }
        }
        Some(Darken) => {
            for x in 0..imag2.width() {
                for y in 0..imag2.height() {
                    let Rgba([mut r, mut g, mut b, a]) = imag2.get_pixel(x, y);
                    let mut rf = r as f64 * 0.75;
                    let mut gf = g as f64 * 0.75;
                    let mut bf = b as f64 * 0.75;
                    r = rf as u8;
                    g = gf as u8;
                    b = bf as u8;
                    imag2.put_pixel(x, y, Rgba([r, g, b, a]));
                }
            }
        }
        Some(DarkenMuch) => {
            for x in 0..imag2.width() {
                for y in 0..imag2.height() {
                    let Rgba([mut r, mut g, mut b, a]) = imag2.get_pixel(x, y);
                    let mut rf = r as f64 * 0.4;
                    let mut gf = g as f64 * 0.4;
                    let mut bf = b as f64 * 0.4;
                    r = rf as u8;
                    g = gf as u8;
                    b = bf as u8;
                    imag2.put_pixel(x, y, Rgba([r, g, b, a]));
                }
            }
        }
        _ => {}
    }
    let top = match sprite.get("top") {
        None => imag2.height() as i64 / -2,
        Some(s) => s.parse::<i64>().unwrap()
    };
    let bottom = match sprite.get("bottom") {
        None => imag2.height() as i64 + top,
        Some(s) => s.parse::<i64>().unwrap()
    };
    let left = match sprite.get("left") {
        None => imag2.width() as i64 / -2,
        Some(s) => s.parse::<i64>().unwrap()
    };
    let right = match sprite.get("right") {
        None => imag2.width() as i64 + left,
        Some(s) => s.parse::<i64>().unwrap()
    };
    let xx = match sprite.get("offsetX") {
        None => 0,
        Some(s) => s.parse::<i64>().unwrap()
    };
    let yy = match sprite.get("offsetY") {
        None => 0,
        Some(s) => s.parse::<i64>().unwrap()
    };
    // if let Some(Small) = effect {
    //     overlay(
    //         image,
    //         &resize(&imag2, ((right - left) as f64 * 0.8).round() as u32, ((bottom - top) as f64 * 0.8).round() as u32, FilterType::Gaussian),
    //         image.width() as i64 / 2 + ((left + x + xx) as f64 * 0.8) as i64,
    //         image.height() as i64 * 2 / 3 - ((bottom - y - yy) as f64 * 0.8) as i64,
    //     );
    // }
    // else {
    overlay(
        image,
        &resize(&imag2, (right - left) as u32, (bottom - top) as u32, FilterType::Gaussian),
        image.width() as i64 / 2 + left + x + xx,
        image.height() as i64 * 2 / 3 - bottom - y - yy,
    );
    // }
}


fn main() {
    let mut all: HashMap<String, HashMap<String, HashMap<String, String>>> = HashMap::new();
    parse_xml(&mut all, "detail"             );
    parse_xml(&mut all, "effects_0"          );
    parse_xml(&mut all, "entity_0"           );
    parse_xml(&mut all, "entity_1"           );
    parse_xml(&mut all, "entity_2"           );
    parse_xml(&mut all, "entity_3"           );
    parse_xml(&mut all, "entity_4"           );
    parse_xml(&mut all, "entity_5"           );
    parse_xml(&mut all, "entity_6"           );
    parse_xml(&mut all, "entity_7"           );
    // parse_xml(&mut all, "entity_8"           );
    parse_xml(&mut all, "entity_icons"       );
    parse_xml(&mut all, "object_0"           );
    parse_xml(&mut all, "object_1"           );
    parse_xml(&mut all, "orientation_overlay");
    parse_xml(&mut all, "terrain"            );
    parse_xml(&mut all, "transitions"        );
    parse_xml(&mut all, "ui"                 );
    parse_xml(&mut all, "world_decals"       );
    parse_xml(&mut all, "world_detail"       );
    parse_xml(&mut all, "world_detail_1"     );
    parse_xml(&mut all, "world_entity_0"     );
    parse_xml(&mut all, "world_settlement"   );
    parse_xml(&mut all, "world_special"      );
    parse_xml(&mut all, "world_tiles"        );
    parse_xml(&mut all, "world_weather"      );

    // beasts
    direwolf(&all);
    direwolf_frenzied(&all);
    hyena(&all);
    hyena_frenzied(&all);
    ifrit_1(&all);
    ifrit_2(&all);
    ifrit_3(&all);
    snake(&all);
    ghoul_1(&all);
    ghoul_2(&all);
    ghoul_3(&all);
    ghoul_4(&all);
    lindwurm(&all);
    lindwurm_tail(&all);
    unhold_frost(&all);
    unhold_frost_armored(&all);
    unhold(&all);
    unhold_armored(&all);
    unhold_bog(&all);
    spider(&all);
    alp(&all);
    hexe(&all);
    schrat(&all);
    schrat_mini(&all);
    ijirok(&all);
    kraken(&all);
    kraken_tentacle_1(&all);
    kraken_tentacle_2(&all);

    // greenskins
    goblin_skirmisher_1(&all);
    goblin_skirmisher_2(&all);
    goblin_skirmisher_champion(&all);
    goblin_shaman(&all);
    goblin_overseer(&all);
    goblin_ambusher_1(&all);
    goblin_ambusher_2(&all);
    goblin_ambusher_champion(&all);
    goblin_wolfrider(&all);
    goblin_wolf(&all);

    orc_young_1(&all);
    orc_young_2(&all);
    orc_berserk(&all);
    orc_warrior_1(&all);
    orc_warrior_2(&all);
    orc_warrior_champion(&all);
    orc_warlord(&all);
    orc_warlord_champion(&all);

    // undead
    ghost(&all);
    ghost_boss(&all);
    ghost_lorekeeper(&all);
    zombie(&all);
    zombie_armored(&all);
    zombie_armored_shield(&all);
    zombie_player(&all);
    zombie_nomad(&all);
    zombie_nomad_elite(&all);
    zombie_knight(&all);
    zombie_knight_champion(&all);
    zombie_boss(&all);
    necromancer(&all);
    necromancer_champion(&all);
    flesh_golem(&all);
    flesh_golem_big(&all);
    fault_finder(&all);
    diviner(&all);

    skeleton_1(&all);
    skeleton_2(&all);
    skeleton_2_pike(&all);
    skeleton_3(&all);
    skeleton_champion(&all);
    skeleton_3_pike(&all);
    skeleton_priest(&all);
    savant_1(&all);
    savant_2(&all);
    lorekeeper(&all);
    emperor(&all);
    flying_skull(&all);

    // humans
    // brigands
    brigand_thug(&mut all);
    brigand_raider_1(&mut all);
    brigand_raider_2(&mut all);
    brigand_wolf(&mut all);
    brigand_poacher(&mut all);
    brigand_marksman_1(&mut all);
    brigand_marksman_2(&mut all);
    brigand_marauder(&mut all);
    brigand_leader(&mut all);
    brigand_leader_champion(&mut all);
    // barbarians
    barbarian_thrall(&mut all);
    barbarian_reaver(&mut all);
    barbarian_beastmaster(&mut all);
    barbarian_drummer(&mut all);
    barbarian_chosen(&mut all);
    barbarian_chosen_champion(&mut all);
    barbarian_king(&mut all);
    barbarian_king_champion(&mut all);
    barbarian_madman(&mut all);
    // nomads
    nomad_cutthroat(&mut all);
    nomad_outlaw(&mut all);
    nomad_slinger(&mut all);
    nomad_archer(&mut all);
    nomad_leader(&mut all);
    nomad_leader_champion(&mut all);
    nomad_executioner(&mut all);
    nomad_executioner_champion(&mut all);
    blade_dancer(&mut all);
    blade_dancer_champion(&mut all);
    desert_stalker(&mut all);
    desert_stalker_champion(&mut all);
    // civilians
    peasant(&mut all);
    firstborn(&mut all);
    envoy(&mut all);
    citizen(&mut all);
    // militia
    militia(&mut all);
    militia_marksman(&mut all);
    militia_veteran(&mut all);
    militia_captain(&mut all);
    // nobles
    footman(&mut all);
    billman(&mut all);
    arbalester(&mut all);
    bannerman(&mut all);
    man_at_arms(&mut all);
    sergeant(&mut all);
    zweihander(&mut all);
    knight(&mut all);
    knight_champion(&mut all);
    // southern
    indebted(&mut all);
    conscript(&mut all);
    conscript_pike(&mut all);
    gunner(&mut all);
    engineer(&mut all);
    officer(&mut all);
    officer_champion(&mut all);
    assassin(&mut all);
    // bh, glads, elites
    gladiator(&mut all);
    gladiator_champion(&mut all);
    mercenary_1(&mut all);
    mercenary_2(&mut all);
    mercenary_marksman(&mut all);
    bounty_hunter(&mut all);
    bounty_hunter_marksman(&mut all);
    cultist(&mut all);
    oathbringer(&mut all);
    oathbringer_champion(&mut all);
    swordmaster(&mut all);
    swordmaster_champion(&mut all);
    master_archer(&mut all);
    master_archer_champion(&mut all);
    hedge_knight(&mut all);
    hedge_knight_champion(&mut all);
    caravan_hand(&mut all);
    caravan_guard(&mut all);

    donkey(&mut all);
    spider_eggs(&mut all);
    vase(&mut all);
    catapult(&mut all);
    mortar(&mut all);
    flesh_cradle(&mut all);

    wardog(&mut all);
    warhound(&mut all);
    wolf(&mut all);
}


fn wardog(all: &mut HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_player");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_3", "bust_dog_01_body_02");
    print_sprite(&mut image, &all, "entity_3", "bust_dog_01_head_02");
    flip_horizontal_in_place(&mut image);
    image.save("6/wardog.png").unwrap();
}


fn warhound(all: &mut HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_player");
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_5", "bust_hound_01_body");
    print_sprite(&mut image, &all, "entity_5", "bust_hound_01_head");
    flip_horizontal_in_place(&mut image);
    image.save("6/warhound.png").unwrap();
}


fn wolf(all: &mut HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_0", "bust_base_player");
    print_sprite_offset(&mut image, &all, "entity_2", "bust_wolf_02_body", 0, -10);
    print_sprite_offset(&mut image, &all, "entity_2", "bust_wolf_02_head", 0, -10);
    image.save("6/wolf.png").unwrap();
}


fn donkey(all: &mut HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_3", "donkey_tactical");
    flip_horizontal_in_place(&mut image);
    image.save("6/donkey.png").unwrap();
}


fn spider_eggs(all: &mut HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "entity_4", "nest_01");
    image.save("6/spider-eggs.png").unwrap();
}


fn vase(all: &mut HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "object_1", "phylactery");
    image.save("6/vase.png").unwrap();
}


fn catapult(all: &mut HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(250, 300);
    flip_horizontal_in_place(&mut image);
    print_sprite(&mut image, &all, "entity_2", "greenskin_catapult_bottom");
    print_sprite(&mut image, &all, "entity_2", "greenskin_catapult_top");
    flip_horizontal_in_place(&mut image);
    image.save("6/catapult.png").unwrap();
}


fn mortar(all: &mut HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(250, 200);
    print_sprite(&mut image, &all, "entity_6", "mortar_02");
    image.save("6/mortar.png").unwrap();
}


fn flesh_cradle(all: &mut HashMap<String, HashMap<String, HashMap<String, String>>>) {
    let mut image = RgbaImage::new(150, 200);
    print_sprite(&mut image, &all, "object_1", "flesh_cradle_01_bottom");
    print_sprite(&mut image, &all, "object_1", "flesh_cradle_01_top");
    image.save("6/flesh-cradle.png").unwrap();
}