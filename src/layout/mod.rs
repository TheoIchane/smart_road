use sdl2::rect::Rect;
use sdl2::render::{Texture, WindowCanvas};
use sdl2::ttf::Font;

use crate::traffic::Stats;

pub fn update_layout(canvas: &mut WindowCanvas, texture: &Texture) {
    board(canvas, texture, 0, 0);
    board(canvas, texture, 520, 0);
    board(canvas, texture, 0, 520);
    board(canvas, texture, 520, 520);
    let mut r1: Rect;
    let mut r2: Rect;

    r1 = Rect::new(48, 608, 16, 16);
    for j in 0..6 {
        for i in 0..18 {
            r2 = Rect::new(280 + 40 * j, 45 * i, 40, 45);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
    r1 = Rect::new(48, 608, 16, 16);
    for j in 0..6 {
        for i in 0..18 {
            r2 = Rect::new(45 * i, 280 + 40 * j, 45, 40);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }

    // Ligne centrale verticale
    for i in 0..20 {
        r1 = Rect::new(22, 640, 6, 15);
        r2 = Rect::new(397, 0 + 40 * i, 10, 40);
        canvas.copy(texture, r1, r2).unwrap();
    }
    // Ligne centrale horizontale
    for i in 0..20 {
        r1 = Rect::new(54, 640, 6, 15);
        r2 = Rect::new(0 + 40 * i, 397, 40, 10);
        canvas.copy(texture, r1, r2).unwrap();
    }

    // Tirets de séparation des voies - verticaux (avant l'intersection)
    // Séparation entre voie 1 et 2 (x=320)
    for i in 0..7 {
        if i % 2 == 1 {
            r1 = Rect::new(22, 640, 6, 15);
            r2 = Rect::new(318, 0 + 40 * i, 4, 25);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
    // Séparation entre voie 2 et 3 (x=360)
    for i in 0..7 {
        if i % 2 == 1 {
            r1 = Rect::new(22, 640, 6, 15);
            r2 = Rect::new(358, 0 + 40 * i, 4, 25);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
    // Séparation entre voie 4 et 5 (x=440)
    for i in 0..7 {
        if i % 2 == 1 {
            r1 = Rect::new(22, 640, 6, 15);
            r2 = Rect::new(438, 0 + 40 * i, 4, 25);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
    // Séparation entre voie 5 et 6 (x=480)
    for i in 0..7 {
        if i % 2 == 1 {
            r1 = Rect::new(22, 640, 6, 15);
            r2 = Rect::new(478, 0 + 40 * i, 4, 25);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }

    // Tirets de séparation des voies - verticaux (après l'intersection)
    // Séparation entre voie 1 et 2 (x=320)
    for i in 13..20 {
        if i % 2 == 1 {
            r1 = Rect::new(22, 640, 6, 15);
            r2 = Rect::new(318, 0 + 40 * i, 4, 25);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
    // Séparation entre voie 2 et 3 (x=360)
    for i in 13..20 {
        if i % 2 == 1 {
            r1 = Rect::new(22, 640, 6, 15);
            r2 = Rect::new(358, 0 + 40 * i, 4, 25);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
    // Séparation entre voie 4 et 5 (x=440)
    for i in 13..20 {
        if i % 2 == 1 {
            r1 = Rect::new(22, 640, 6, 15);
            r2 = Rect::new(438, 0 + 40 * i, 4, 25);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
    // Séparation entre voie 5 et 6 (x=480)
    for i in 13..20 {
        if i % 2 == 1 {
            r1 = Rect::new(22, 640, 6, 15);
            r2 = Rect::new(478, 0 + 40 * i, 4, 25);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }

    // Tirets de séparation des voies - horizontaux (avant l'intersection)
    // Séparation entre voie 1 et 2 (y=320)
    for i in 0..7 {
        if i % 2 == 1 {
            r1 = Rect::new(54, 640, 6, 15);
            r2 = Rect::new(0 + 40 * i, 318, 25, 4);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
    // Séparation entre voie 2 et 3 (y=360)
    for i in 0..7 {
        if i % 2 == 1 {
            r1 = Rect::new(54, 640, 6, 15);
            r2 = Rect::new(0 + 40 * i, 358, 25, 4);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
    // Séparation entre voie 4 et 5 (y=440)
    for i in 0..7 {
        if i % 2 == 1 {
            r1 = Rect::new(54, 640, 6, 15);
            r2 = Rect::new(0 + 40 * i, 438, 25, 4);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
    // Séparation entre voie 5 et 6 (y=480)
    for i in 0..7 {
        if i % 2 == 1 {
            r1 = Rect::new(54, 640, 6, 15);
            r2 = Rect::new(0 + 40 * i, 478, 25, 4);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }

    // Tirets de séparation des voies - horizontaux (après l'intersection)
    // Séparation entre voie 1 et 2 (y=320)
    for i in 13..20 {
        if i % 2 == 1 {
            r1 = Rect::new(54, 640, 6, 15);
            r2 = Rect::new(0 + 40 * i, 318, 25, 4);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
    // Séparation entre voie 2 et 3 (y=360)
    for i in 13..20 {
        if i % 2 == 1 {
            r1 = Rect::new(54, 640, 6, 15);
            r2 = Rect::new(0 + 40 * i, 358, 25, 4);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
    // Séparation entre voie 4 et 5 (y=440)
    for i in 13..20 {
        if i % 2 == 1 {
            r1 = Rect::new(54, 640, 6, 15);
            r2 = Rect::new(0 + 40 * i, 438, 25, 4);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
    // Séparation entre voie 5 et 6 (y=480)
    for i in 13..20 {
        if i % 2 == 1 {
            r1 = Rect::new(54, 640, 6, 15);
            r2 = Rect::new(0 + 40 * i, 478, 25, 4);
            canvas.copy(texture, r1, r2).unwrap();
        }
    }
}

fn board(canvas: &mut WindowCanvas, texture: &Texture, abs_x: i32, abs_y: i32) {
    // top left
    let mut src = Rect::new(208, 608, 16, 16);
    let mut dst = Rect::new(abs_x + 0, abs_y + 0, 32, 32);
    canvas.copy(texture, src, dst).unwrap();

    // top side
    src = Rect::new(272, 608, 16, 16);
    for i in 0..7 {
        dst = Rect::new(abs_x + 32 + i * 32, abs_y + 0, 32, 32);
        canvas.copy(texture, src, dst).unwrap();
    }

    // top right
    src = Rect::new(304, 608, 16, 16);
    dst = Rect::new(abs_x + 250, abs_y + 0, 32, 32);
    canvas.copy(texture, src, dst).unwrap();

    // left side
    src = Rect::new(208, 640, 16, 16);
    for i in 0..7 {
        dst = Rect::new(abs_x + 0, abs_y + 32 + i * 32, 32, 32);
        canvas.copy(texture, src, dst).unwrap();
    }

    // right side
    src = Rect::new(304, 640, 16, 16);
    for i in 0..7 {
        dst = Rect::new(abs_x + 250, abs_y + 32 + i * 32, 32, 32);
        canvas.copy(texture, src, dst).unwrap();
    }

    // bottom right
    src = Rect::new(304, 704, 16, 16);
    dst = Rect::new(abs_x + 250, abs_y + 250, 32, 32);
    canvas.copy(texture, src, dst).unwrap();

    // bottom side
    src = Rect::new(272, 704, 16, 16);
    for i in 0..7 {
        dst = Rect::new(abs_x + 32 + i * 32, abs_y + 250, 32, 32);
        canvas.copy(texture, src, dst).unwrap();
    }

    // bottom left
    src = Rect::new(208, 704, 16, 16);
    dst = Rect::new(abs_x + 0, abs_y + 250, 32, 32);
    canvas.copy(texture, src, dst).unwrap();

    //inside
    src = Rect::new(336, 640, 16, 16);
    for i in 0..7 {
        for j in 0..7 {
            dst = Rect::new(abs_x + 30 + j * 32, abs_y + 30 + i * 32, 32, 32);
            canvas.copy(texture, src, dst).unwrap();
        }
    }
}

pub fn stats_layout(canvas: &mut WindowCanvas, stats: Stats, font: &Font, _texture: &Texture) {
    use sdl2::pixels::Color;

    // Fond noir
    canvas.set_draw_color(Color::BLACK);
    canvas.clear();

    let mut surface = font
        .render("statistics")
        .blended(Color::WHITE)
        .unwrap();
    let mut size = surface.size();
    let texture_creator = canvas.texture_creator();
    let mut texture = texture_creator
        .create_texture_from_surface(&surface)
        .unwrap();
    let mut rect = Rect::new(280, 280, size.0 / 8, size.1 / 8);
    canvas.copy(&texture, None, rect).unwrap();
    for i in 0..8 {
        let text = match i {
            0 => format!("total cars: {}", stats.total_cars),
            1 => format!("nbr of passed cars: {}", stats.nbr_passed),
            2 => format!("avg velocity: {:.2} px/s", stats.average_velocity),
            3 => format!("max velocity: {} px/s", stats.max_velocity),
            4 => format!("min velocity: {} px/s", stats.min_velocity),
            5 => format!("max time: {} s", stats.max_time),
            6 => format!("min time: {} s", stats.min_time),
            7 => format!("close calls: {}", stats.close_calls),
            _ => String::new(),
        };
        surface = font
            .render(&text)
            .blended(Color::WHITE)
            .unwrap();
        size = surface.size();
        rect = Rect::new(280, 320 + 25 * i, size.0 / 8, size.1 / 8);
        texture = texture_creator
            .create_texture_from_surface(&surface)
            .unwrap();
        canvas.copy(&texture, None, rect).unwrap();
    }
}
