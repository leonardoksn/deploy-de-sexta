//! The materials of the game: which texture, tint and glow each surface has.

use crate::prelude::*;

/// How the fragment shader treats the surface.
#[derive(Clone, Copy, PartialEq)]
pub enum Finish {
    Lit,
    /// Blended; the brightness of the texture is the opacity.
    Glass,
    /// Fades with distance, but the fog never swallows it.
    Beacon,
    /// Letters: only where the texture is opaque.
    Cutout,
    /// Gives light and takes none; black is a hole.
    Glint,
}

#[derive(Clone, Copy)]
pub struct Look {
    pub tile: u32,
    pub tint: Vec3,
    /// Repeats of the texture per metre, projected on the faces of the box.
    pub scale: Vec2,
    pub offset: Vec2,
    /// Of the light it gives, over its own colour.
    pub glow: Vec3,
    pub energy: f32,
    pub finish: Finish,
}

impl Default for Look {
    fn default() -> Look {
        Look {
            tile: 0,
            tint: Vec3 { x: 1.0, y: 1.0, z: 1.0 },
            scale: Vec2 { x: 1.0, y: 1.0 },
            offset: Vec2 { x: 0.0, y: 0.0 },
            glow: Vec3 { x: 0.0, y: 0.0, z: 0.0 },
            energy: 0.0,
            finish: Finish::Lit,
        }
    }
}

pub const WHITE: Vec3 = Vec3 { x: 1.0, y: 1.0, z: 1.0 };
pub const TOP: Vec2 = Vec2 { x: 0.0, y: 0.5 };

pub const PAINT: Look = Look {
    tile: 0,
    tint: WHITE,
    scale: Vec2 { x: 1.4, y: 1.4 },
    offset: Vec2 { x: 0.0, y: 0.0 },
    glow: Vec3::ZERO,
    energy: 0.0,
    finish: Finish::Lit,
};

/// Once from the ceiling to the floor, whatever the wall is made of: the two colours of the paint meet at the
/// same height in every room and go around the corners.
const WALL_SCALE: Vec2 = Vec2 { x: 0.37, y: 1.0 / HEIGHT };

const fn walls(tile: u32, tint: Vec3) -> Look {
    Look { tile, tint, scale: WALL_SCALE, ..PAINT }
}

// The floors, the ceiling and the walls.
pub const CARPET: Look = stuff(T_CARPET, WHITE, 0.5);
pub const PLANKS: Look = stuff(T_PLANKS, WHITE, 0.5);
pub const CEILING: Look = stuff(T_CEILING, WHITE, 0.4);
pub const TILES: Look = stuff(T_TILE, WHITE, 0.5);
pub const PARQUET: Look = stuff(T_PLANKS, v3(1.12, 0.92, 0.8), 0.7);
pub const DARK_PARQUET: Look = stuff(T_PLANKS, v3(0.74, 0.62, 0.58), 0.6);
pub const CONCRETE: Look = walls(T_CONCRETE, WHITE);
pub const WALL_WHITE: Look = walls(T_WALL, WHITE);
pub const WALL_MEETING: Look = walls(T_WALL, v3(0.82, 0.9, 0.95));
pub const WALL_OFFICE: Look = walls(T_WALL, v3(1.05, 0.78, 0.66));
/// The paint of the frame of a fire door.
pub const FIRE_RED: Look = stuff(T_METAL, v3(1.15, 0.22, 0.16), 1.2);
/// Glass that lets no shape through, between its metal profiles.
pub const FROSTED: Look =
    Look { glow: Vec3 { x: 0.72, y: 0.8, z: 0.9 }, energy: 0.02, ..walls(T_FROSTED, WHITE) };
/// The lit face of the spot over the sign, and the display of a coffee machine.
pub const SIGN_SPOT: Look = Look { glow: Vec3 { x: 0.55, y: 0.7, z: 1.0 }, energy: 1.2, ..stuff(T_PLAIN, WHITE, 1.0) };
pub const COFFEE_DISPLAY: Look =
    Look { glow: Vec3 { x: 1.0, y: 0.62, z: 0.25 }, energy: 1.0, ..stuff(T_PLAIN, v3(0.3, 0.2, 0.1), 1.0) };
/// Shut blinds behind the glass.
pub const BLINDS: Look = stuff(T_METAL, v3(0.82, 0.82, 0.76), 1.2);
pub const PANELLING: Look = walls(T_PANELLING, WHITE);
/// The tiles are square: these repeat.
pub const TILE_WALL: Look = Look { scale: Vec2 { x: 0.37, y: 0.37 }, ..walls(T_TILE_WALL, WHITE) };
pub const NIGHT_WINDOW: Look = Look { tile: T_NIGHT_WINDOW, scale: Vec2 { x: 0.5, y: 1.0 / HEIGHT }, glow: WHITE, energy: 0.9, ..PAINT };
pub const GLASS: Look = Look {
    tile: T_GLASS,
    tint: Vec3 { x: 0.62, y: 0.74, z: 0.7 },
    scale: Vec2 { x: 0.4, y: 1.0 / HEIGHT },
    offset: TOP,
    finish: Finish::Glass,
    ..PAINT
};

// What the furniture is made of.
pub const WOOD: Look = stuff(T_WOOD, v3(1.15, 1.1, 1.05), 0.7);
pub const WOOD_DARK: Look = stuff(T_WOOD, v3(0.66, 0.6, 0.6), 0.7);
pub const LAMINATE: Look = stuff(T_LAMINATE, WHITE, 0.8);
pub const PLASTIC_DARK: Look = stuff(T_PLASTIC, v3(0.36, 0.36, 0.39), 1.6);
pub const PLASTIC_LIGHT: Look = stuff(T_PLASTIC, v3(1.1, 1.06, 0.92), 1.4);
pub const METAL: Look = stuff(T_METAL, WHITE, 0.9);
pub const IRON: Look = stuff(T_METAL, v3(0.62, 0.62, 0.64), 1.2);
pub const DRAWERS: Look = stuff(T_METAL, v3(0.95, 0.92, 0.82), 1.1);
pub const LOCKER: Look = stuff(T_METAL, v3(0.7, 0.85, 0.87), 0.7);
pub const WEAVE: Look = stuff(T_WEAVE, v3(0.62, 0.62, 0.68), 1.6);
pub const FELT: Look = stuff(T_WEAVE, v3(1.25, 1.2, 1.1), 0.9);
pub const FABRIC_DARK: Look = stuff(T_WEAVE, v3(0.62, 0.5, 0.52), 1.2);
pub const FRAME: Look = stuff(T_DOOR, v3(1.3, 1.25, 1.2), 0.5);
pub const DRY: Look = stuff(T_LEAF, WHITE, 1.0);
pub const PINE: Look = stuff(T_LEAF, v3(0.62, 0.95, 0.7), 3.0);
pub const SHEET: Look = stuff(T_PAPER, WHITE, 1.0);
pub const CARDBOARD: Look = stuff(T_CARDBOARD, WHITE, 1.3);
pub const HOLE: Look = stuff(T_VOID, WHITE, 1.0);
pub const CERAMIC: Look = stuff(T_PLAIN, v3(0.92, 0.92, 0.84), 1.2);
pub const WATER: Look = stuff(T_PLASTIC, v3(0.6, 0.85, 0.95), 1.2);
pub const SKIN: Look = stuff(T_SKIN, WHITE, 2.2);

pub const TUBE: Look = shining(stuff(T_PLASTIC, v3(1.4, 1.5, 1.35), 1.0), 2.2);
pub const BATTERY: Look = Look { tint: Vec3 { x: 0.9, y: 0.6, z: 0.12 }, glow: WHITE, energy: 0.35, ..PAINT };
pub const WARM_BULB: Look = Look { glow: Vec3 { x: 1.0, y: 0.75, z: 0.4 }, energy: 1.6, ..PAINT };
pub const BULB: Look = Look { glow: WHITE, energy: 2.4, ..PAINT };

/// O lampejo do que se procura: se soma à imagem, sem receber luz nem sumir na névoa.
pub const GLINT_PAPER: Look =
    Look { glow: Vec3 { x: 1.0, y: 0.72, z: 0.22 }, energy: 5.0, finish: Finish::Glint, ..stuff(T_PLAIN, WHITE, 1.0) };
pub const GLINT_ITEM: Look = Look { glow: Vec3 { x: 0.55, y: 0.78, z: 1.0 }, ..GLINT_PAPER };

// These use the coordinates of the panel.
pub const DIFFUSER: Look = Look { tile: T_DIFFUSER, ..PAINT };
pub const LEAF: Look = Look { tile: T_LEAF, tint: Vec3 { x: 1.5, y: 1.5, z: 1.5 }, ..PAINT };
pub const SCREEN: Look = Look { tile: T_SCREEN, energy: 1.7, finish: Finish::Beacon, ..PAINT };
pub const WHITEBOARD: Look = Look { tile: T_WHITEBOARD, ..PAINT };
pub const BADGE: Look = Look { tile: T_BADGE, glow: WHITE, energy: 0.03, ..PAINT };
pub const EXIT_SIGN: Look = Look { tile: T_EXIT_SIGN, energy: 1.5, finish: Finish::Beacon, ..PAINT };
pub const CALL_BUTTON: Look = Look { tint: Vec3 { x: 0.9, y: 0.66, z: 0.38 }, energy: 1.4, finish: Finish::Beacon, ..PAINT };
pub const BIG_SCREEN: Look = Look { tint: Vec3 { x: 0.1, y: 0.24, z: 0.42 }, energy: 1.0, finish: Finish::Beacon, ..PAINT };
pub const SCREEN_BLANK: Look = Look { tint: Vec3 { x: 0.07, y: 0.15, z: 0.2 }, energy: 1.0, finish: Finish::Beacon, ..PAINT };

/// A plaquinha do número de uma sala: metal pintado, encardido.
pub const PLATE_METAL: Look = stuff(T_METAL, v3(0.78, 0.74, 0.62), 4.0);
pub const PLATE_GRIME: Look = stuff(T_METAL, v3(0.3, 0.25, 0.18), 6.0);
/// Tinta que não dá luz: só se lê com a lanterna.
pub const PLATE_INK: Look = Look { glow: Vec3 { x: 0.0, y: 0.0, z: 0.0 }, energy: 0.0, ..INK };

/// Lettering, coloured by the paint.
pub const INK: Look = Look { tile: T_FONT, glow: WHITE, energy: 1.0, finish: Finish::Cutout, ..PAINT };

pub fn to_linear(c: Vec3) -> Vec3 {
    v3(c.x.max(0.0).powf(2.2), c.y.max(0.0).powf(2.2), c.z.max(0.0).powf(2.2))
}
