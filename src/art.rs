//! Pixel-art sprites and icons, drawn from text bitmaps at startup
//! (procedural-placeholder-assets).

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crypt_core::card::Card;
use crypt_core::enemy::{EnemyKind, Move};

/// Every icon the demo draws (demo FR-010).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Strike,
    Guard,
    Kick,
    Snare,
    Fill,
    Swoop,
    Hit,
    Splat,
    WindUp,
    Stagger,
    Evade,
    Rimshot,
    Ghost,
    Breath,
    Choke,
    Echo,
    Backbeat,
    Steady,
    Crescendo,
    Lock,
    Upstroke,
    Push,
    Clave,
    Sidestick,
    Cowbell,
    CrossStick,
    Call,
}

impl Icon {
    pub fn for_card(card: Card) -> Icon {
        match card {
            Card::StickStrike => Icon::Strike,
            Card::GuardRoll => Icon::Guard,
            Card::KickDrum => Icon::Kick,
            Card::SnareRoll => Icon::Snare,
            Card::DrumFill => Icon::Fill,
            Card::Rimshot => Icon::Rimshot,
            Card::GhostNote => Icon::Ghost,
            Card::Breath => Icon::Breath,
            Card::CymbalChoke => Icon::Choke,
            Card::Backbeat => Icon::Backbeat,
            Card::SteadyHands => Icon::Steady,
            Card::Crescendo => Icon::Crescendo,
            Card::LockIn => Icon::Lock,
            Card::Upstroke => Icon::Upstroke,
            Card::Push => Icon::Push,
            Card::Clave => Icon::Clave,
            Card::Sidestick => Icon::Sidestick,
            Card::Cowbell => Icon::Cowbell,
            Card::CrossStick => Icon::CrossStick,
        }
    }

    pub fn for_move(m: Move) -> Icon {
        match m {
            Move::Swoop => Icon::Swoop,
            Move::Strike => Icon::Hit,
            Move::Splat => Icon::Splat,
            Move::Echo => Icon::Echo,
            Move::Call => Icon::Call,
        }
    }
}

#[derive(Resource)]
pub struct Art {
    pub player: Handle<Image>,
    pub bat: Handle<Image>,
    pub skeleton: Handle<Image>,
    pub slime: Handle<Image>,
    pub wisp: Handle<Image>,
    pub drummer: Handle<Image>,
    icons: HashMap<Icon, Handle<Image>>,
}

impl Art {
    pub fn icon(&self, icon: Icon) -> Handle<Image> {
        self.icons[&icon].clone()
    }

    pub fn enemy(&self, kind: EnemyKind) -> Handle<Image> {
        match kind {
            EnemyKind::Bat => self.bat.clone(),
            EnemyKind::Skeleton => self.skeleton.clone(),
            EnemyKind::GreenSlime => self.slime.clone(),
            EnemyKind::EchoWisp => self.wisp.clone(),
            EnemyKind::BoneDrummer => self.drummer.clone(),
        }
    }
}

pub struct ArtPlugin;

impl Plugin for ArtPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, load_art);
    }
}

fn color(c: char) -> [u8; 4] {
    match c {
        '.' => [0, 0, 0, 0],
        'k' => [20, 18, 24, 255],    // outline / eyes
        'w' => [245, 240, 225, 255], // bone, white
        'h' => [92, 58, 34, 255],    // hair
        's' => [236, 188, 150, 255], // skin
        'r' => [196, 48, 56, 255],   // red
        'b' => [52, 84, 168, 255],   // blue
        'y' => [240, 200, 64, 255],  // gold
        'p' => [138, 76, 168, 255],  // purple
        'q' => [86, 44, 112, 255],   // dark purple
        'e' => [255, 72, 72, 255],   // red eyes
        'g' => [84, 186, 84, 255],   // green
        'l' => [170, 236, 140, 255], // light green
        'd' => [40, 112, 52, 255],   // dark green
        'o' => [236, 136, 40, 255],  // orange
        'c' => [96, 200, 232, 255],  // cyan
        'a' => [150, 150, 160, 255], // grey
        _ => panic!("no colour for {c:?}"),
    }
}

/// RGBA bytes of a text bitmap. Every row must have the same width.
pub fn bitmap(rows: &[&str]) -> (u32, u32, Vec<u8>) {
    let width = rows[0].chars().count();
    let mut data = Vec::with_capacity(width * rows.len() * 4);
    for row in rows {
        assert_eq!(row.chars().count(), width, "ragged bitmap row {row:?}");
        for c in row.chars() {
            data.extend(color(c));
        }
    }
    (width as u32, rows.len() as u32, data)
}

/// The bitmap turned a quarter-turn clockwise `turns` times.
fn rotate(rows: &[&str], turns: u8) -> Vec<String> {
    let mut grid: Vec<Vec<char>> = rows.iter().map(|r| r.chars().collect()).collect();
    for _ in 0..turns {
        let h = grid.len();
        let w = grid[0].len();
        grid = (0..w)
            .map(|x| (0..h).rev().map(|y| grid[y][x]).collect())
            .collect();
    }
    grid.into_iter().map(|r| r.into_iter().collect()).collect()
}

fn image(rows: &[&str]) -> Image {
    let (w, h, data) = bitmap(rows);
    let mut image = Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}

pub const PLAYER: &[&str] = &[
    "....hhhh....",
    "...hhhhhh...",
    "...hssssh...",
    "...skssks...",
    "...ssssss...",
    "....ssss....",
    "..rrrrrrrr..",
    ".srrryyrrrs.",
    ".s.rrrrrr.s.",
    "...bbbbbb...",
    "...bb..bb...",
    "..kkk..kkk..",
];

pub const BAT: &[&str] = &[
    "............",
    "............",
    "q..........q",
    "qq...pp...qq",
    "qqq.pppp.qqq",
    "qqqqpeepqqqq",
    ".qqqppppqqq.",
    "..qq.pp.qq..",
    "...q....q...",
    "............",
    "............",
    "............",
];

pub const SKELETON: &[&str] = &[
    "....wwww....",
    "...wwwwww...",
    "...wkwwkw...",
    "...wwwwww...",
    "....wkkw....",
    ".....ww.....",
    "..wwwwwwww..",
    "..w.wkkw.w..",
    "..w.wwww.w..",
    "....w..w....",
    "....w..w....",
    "...ww..ww...",
];

pub const SLIME: &[&str] = &[
    "............",
    "............",
    "............",
    ".....gg.....",
    "....gggg....",
    "...gllgggg..",
    "..glggggggg.",
    "..gggkggkgg.",
    ".ggggggggggg",
    ".ggggggggggg",
    "..ddddddddd.",
    "............",
];

pub const WISP: &[&str] = &[
    "............",
    ".....cc.....",
    "....cwwc....",
    "...cwwwwc...",
    "..cwkwwkwc..",
    "..cwwwwwwc..",
    "...cwkkwc...",
    "...cwwwwc...",
    "....cwwc.c..",
    ".c...cc.c...",
    "..c.c..c....",
    "...c........",
];

pub const DRUMMER: &[&str] = &[
    "....wwww....",
    "...wwwwww...",
    "...wewwew...",
    "...wwwwww...",
    "....wkkw..h.",
    ".h...ww..h..",
    "..hwwwwwwh..",
    "...w.ww.w...",
    "..rrrrrrrr..",
    "..ryyyyyyr..",
    "..rrrrrrrr..",
    "...w....w...",
];

const CALL: &[&str] = &[
    "....wwww", "....w..w", "....w..w", "....w..w", ".www.www", "wwwwwwww", "wwwwwwww", ".ww..ww.",
];

const STRIKE: &[&str] = &[
    "......aw", ".....aw.", "....aw..", "...aw...", "y.aw....", ".yw.....", ".hy.....", "h..y....",
];

const GUARD: &[&str] = &[
    ".cccccc.", "cbbbbbbc", "cbbwwbbc", "cbwwwwbc", "cbbwwbbc", ".cbbbbc.", "..cbbc..", "...cc...",
];

const KICK: &[&str] = &[
    "..rrrr..", ".rwwwwr.", "rwwkkwwr", "rwkwwkwr", "rwkwwkwr", "rwwkkwwr", ".rwwwwr.", "..rrrr..",
];

const SNARE: &[&str] = &[
    "y.....y.", ".y...y..", "..y.y...", "aaaaaaaa", "awwwwwwa", "arararar", "awwwwwwa", "aaaaaaaa",
];

const FILL: &[&str] = &[
    "...ooo..", "....ooo.", ".....ooo", "oooooooo", "oooooooo", ".....ooo", "....ooo.", "...ooo..",
];

const RIMSHOT: &[&str] = &[
    "y......y", ".y....y.", "..aaaa..", ".awwwwa.", "yawwwway", ".awwwwa.", "..aaaa..", "y......y",
];

const GHOST: &[&str] = &[
    "..aaaa..", ".awwwwa.", "awkwwkwa", "awwwwwwa", "awwwwwwa", "awwwwwwa", "awawwawa", "a.a..a.a",
];

const BREATH: &[&str] = &[
    "........", ".cc.....", "c..c....", "...c.cc.", "..c.c..c", ".c.....c", "c....cc.", "........",
];

const CHOKE: &[&str] = &[
    "...yy...", ".yyyyyy.", "yyyyyyyy", "...ss...", "..ssss..", ".ssssss.", ".ssssss.", "..ssss..",
];

const ECHO: &[&str] = &[
    "c......c", ".c....c.", "..cwwc..", ".cwwwwc.", ".cwwwwc.", "..cwwc..", ".c....c.", "c......c",
];

const BACKBEAT: &[&str] = &[
    "..y..y..", ".y..y...", "y..y....", "aaaaaaaa", "awwwwwwa", "arararar", "awwwwwwa", "aaaaaaaa",
];

const STEADY: &[&str] = &[
    ".s.s.s..", ".s.s.s..", ".s.s.s.s", ".sssss.s", ".sssssss", ".ssssss.", "..ssss..", "..ssss..",
];

const CRESCENDO: &[&str] = &[
    "......pp", "....pp..", "..pp....", "pp......", "pp......", "..pp....", "....pp..", "......pp",
];

const LOCK: &[&str] = &[
    "..aaaa..", ".a....a.", ".a....a.", "yyyyyyyy", "yyykkyyy", "yyykkyyy", "yyyykyyy", "yyyyyyyy",
];

const UPSTROKE: &[&str] = &[
    "...oo...", "..oooo..", ".oooooo.", "...oo...", "...oo...", "...oo...", "o.o..o.o", "........",
];

const PUSH: &[&str] = &[
    "....r...", "....rr..", "r.rrrrr.", "..rrrrrr", "r.rrrrr.", "....rr..", "....r...", "........",
];

const CLAVE: &[&str] = &[
    "hh......", ".hh.....", "..hh....", "...hh...", "....hh..", ".oo..hh.", "oo....hh", "o.......",
];

const SIDESTICK: &[&str] = &[
    "......hh", ".....hh.", "aaaahaaa", "awwhwwwa", "awhwwwwa", "ahrarara", "hwwwwwwa", "aaaaaaaa",
];

const COWBELL: &[&str] = &[
    "...aa...", "..yyyy..", "..yyyy..", ".yyyyyy.", ".yyyyyy.", "yyyyyyyy", "yyyyyyyy", "...kk...",
];

const CROSS_STICK: &[&str] = &[
    "h......h", ".h....h.", "..h..h..", "...hh...", "...hh...", "..h..h..", ".h....h.", "y......y",
];

const ARROW_UP: &[&str] = &[
    "...cc...", "..cccc..", ".cccccc.", "cccccccc", "...cc...", "...cc...", "...cc...", "...cc...",
];

const STAGGER: &[&str] = &[
    "y......y", ".y.yy.y.", "..yyyy..", ".yy..yy.", ".yy..yy.", "..yyyy..", ".y.yy.y.", "y......y",
];

const HIT: &[&str] = &[
    "e..ee..e", ".e.ee.e.", "..eeee..", "eeeyyeee", "eeeyyeee", "..eeee..", ".e.ee.e.", "e..ee..e",
];

const WIND_UP: &[&str] = &[
    "...yy...", "...yy...", "...yy...", "...yy...", "...yy...", "........", "...yy...", "...yy...",
];

const SPLAT: &[&str] = &[
    "l..g..l.", ".l.g.l..", "..ggg...", "gggogggg", "..ggg...", ".l.g.l..", "l..g..l.", "........",
];

fn load_art(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut add = |rows: &[&str]| images.add(image(rows));
    let mut icons = HashMap::new();
    icons.insert(Icon::Strike, add(STRIKE));
    icons.insert(Icon::Guard, add(GUARD));
    icons.insert(Icon::Kick, add(KICK));
    icons.insert(Icon::Snare, add(SNARE));
    icons.insert(Icon::Fill, add(FILL));
    icons.insert(Icon::Hit, add(HIT));
    icons.insert(Icon::Stagger, add(STAGGER));
    icons.insert(Icon::Evade, add(FILL));
    icons.insert(Icon::WindUp, add(WIND_UP));
    icons.insert(Icon::Splat, add(SPLAT));
    icons.insert(Icon::Rimshot, add(RIMSHOT));
    icons.insert(Icon::Ghost, add(GHOST));
    icons.insert(Icon::Breath, add(BREATH));
    icons.insert(Icon::Choke, add(CHOKE));
    icons.insert(Icon::Echo, add(ECHO));
    icons.insert(Icon::Backbeat, add(BACKBEAT));
    icons.insert(Icon::Steady, add(STEADY));
    icons.insert(Icon::Crescendo, add(CRESCENDO));
    icons.insert(Icon::Lock, add(LOCK));
    icons.insert(Icon::Upstroke, add(UPSTROKE));
    icons.insert(Icon::Push, add(PUSH));
    icons.insert(Icon::Clave, add(CLAVE));
    icons.insert(Icon::Sidestick, add(SIDESTICK));
    icons.insert(Icon::Cowbell, add(COWBELL));
    icons.insert(Icon::CrossStick, add(CROSS_STICK));
    icons.insert(Icon::Call, add(CALL));
    // A Swoop is a Fly turned upside down.
    let rows = rotate(ARROW_UP, 2);
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    icons.insert(Icon::Swoop, add(&rows));
    commands.insert_resource(Art {
        player: add(PLAYER),
        bat: add(BAT),
        skeleton: add(SKELETON),
        slime: add(SLIME),
        wisp: add(WISP),
        drummer: add(DRUMMER),
        icons,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bitmap_is_rectangular_and_coloured() {
        for rows in [
            PLAYER,
            BAT,
            SKELETON,
            SLIME,
            STRIKE,
            GUARD,
            KICK,
            SNARE,
            FILL,
            ARROW_UP,
            STAGGER,
            HIT,
            WIND_UP,
            SPLAT,
            WISP,
            RIMSHOT,
            GHOST,
            BREATH,
            CHOKE,
            ECHO,
            BACKBEAT,
            STEADY,
            CRESCENDO,
            LOCK,
            UPSTROKE,
            PUSH,
            CLAVE,
            SIDESTICK,
            COWBELL,
            CROSS_STICK,
            DRUMMER,
            CALL,
        ] {
            let (w, h, data) = bitmap(rows);
            assert_eq!(data.len(), (w * h * 4) as usize);
        }
    }

    #[test]
    fn rotating_the_up_arrow_points_it_right_then_down() {
        let right = rotate(ARROW_UP, 1);
        // The tip of a right arrow is on the right edge, mid-height.
        assert_eq!(right[3].chars().last(), Some('c'));
        assert_eq!(right[0].chars().last(), Some('.'));
        let down = rotate(ARROW_UP, 2);
        assert_eq!(down[7], "...cc...");
        assert_eq!(down[4], "cccccccc");
    }
}
