use ratatui::style::Color;
use super::helpers::*;

//===3Д Сфера====
pub fn draw_sphere(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    bass: f64,
    mid: f64,
    treble: f64,
) {
    let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);
    let max_r = (cx * cx + cy * cy).sqrt() * 0.4 * (1.0 + bass * 0.6);

    for i in 0..300 {
        let angle = (i as f64 * 2.399) % (std::f64::consts::PI * 2.0) + t * 0.2;
        let dist = (i as f64 * 13.0 + t * 10.0) % (max_r * 4.0);
        let z = max_r * 2.5 - dist;
        let scale = 300.0 / (300.0 + z);
        let px = cx + angle.cos() * dist * scale;
        let py = cy + angle.sin() * dist * scale;
        let col = if i % 4 == 0 {
            Color::White
        } else {
            Color::Rgb(80, 100, 150)
        };
        plot(canvas, w, h, px as i32, py as i32, col);
    }

    let lat_steps = 16;
    let lon_steps = 24;

    for i in 1..lat_steps {
        let phi = std::f64::consts::PI * (i as f64 / lat_steps as f64);
        let mut prev: Option<(f64, f64, f64)> = None;
        for j in 0..=lon_steps {
            let theta = 2.0 * std::f64::consts::PI * (j as f64 / lon_steps as f64);
            let deform =
                (theta * 4.0 + t * 3.0).sin() * bass * 0.2 + (phi * 8.0 - t).cos() * mid * 0.1;
            let r = max_r * (1.0 + deform);
            let x = r * phi.sin() * theta.cos();
            let y = r * phi.cos();
            let z = r * phi.sin() * theta.sin();
            let (rx, ry, rz) = rotate_3d(x, y, z, t * 0.5, t * 0.3);
            let scale = 300.0 / (300.0 + rz + max_r);
            let depth = (rz + max_r) / (2.0 * max_r);
            let px = cx + rx * scale;
            let py = cy + ry * scale;
            if let Some((ppx, ppy, _)) = prev {
                let col = if treble > 0.7 && j % 3 == 0 {
                    Color::White
                } else {
                    get_gradient(1.0 - depth)
                };
                draw_line(
                    canvas, w, h, ppx as i32, ppy as i32, px as i32, py as i32, col,
                );
            }
            prev = Some((px, py, rz));
        }
    }

    for j in 0..lon_steps {
        let theta = 2.0 * std::f64::consts::PI * (j as f64 / lon_steps as f64);
        let mut prev: Option<(f64, f64)> = None;
        for i in 0..=lat_steps {
            let phi = std::f64::consts::PI * (i as f64 / lat_steps as f64);
            let deform =
                (theta * 4.0 + t * 3.0).sin() * bass * 0.2 + (phi * 8.0 - t).cos() * mid * 0.1;
            let r = max_r * (1.0 + deform);
            let x = r * phi.sin() * theta.cos();
            let y = r * phi.cos();
            let z = r * phi.sin() * theta.sin();
            let (rx, ry, rz) = rotate_3d(x, y, z, t * 0.5, t * 0.3);
            let scale = 300.0 / (300.0 + rz + max_r);
            let depth = (rz + max_r) / (2.0 * max_r);
            let px = cx + rx * scale;
            let py = cy + ry * scale;
            if let Some((ppx, ppy)) = prev {
                let col = get_gradient(1.0 - depth);
                draw_line(
                    canvas, w, h, ppx as i32, ppy as i32, px as i32, py as i32, col,
                );
            }
            prev = Some((px, py));
        }
    }
}

//===Туннель====

pub fn draw_tunnel(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    freqs: &[f64],
    bass: f64,
) {
    if w < 10 || h < 6 {
        return;
    }

    let (cx, cy) = (w as f64 * 0.5, h as f64 * 0.5);
    let tau = std::f64::consts::TAU;

    let bass = bass.clamp(0.0, 1.0);
    let mid = if freqs.len() > 8 {
        freqs[4..8].iter().sum::<f64>() / 4.0
    } else {
        bass
    }.clamp(0.0, 1.0);

    let treble = if freqs.len() > 24 {
        freqs[20..24].iter().sum::<f64>() / 4.0
    } else {
        0.0
    }.clamp(0.0, 1.0);

    let energy = (bass * 0.65 + mid * 0.25 + treble * 0.1)
        .clamp(0.0, 1.0);

    let speed = 0.7 + bass * 3.5 + mid * 1.2;
    let rotation = t * (0.35 + mid * 0.8);

    let scale = h.min(w) as f64 * 0.48;

    let noise = |n: f64| -> f64 {
        let v = (n.sin() * 43758.5453).abs();
        v.fract()
    };

    let project = |angle: f64, radius: f64, depth: f64| -> (f64, f64) {
        let perspective = 210.0 / depth;
        let distortion = 1.0
            + (angle * 5.0 + t * 1.4).sin() * 0.035
            + (angle * 11.0 - t * 0.8).cos() * 0.018;

        let r = radius * perspective * distortion;

        (
            cx + angle.cos() * r,
            cy + angle.sin() * r * 0.72,
        )
    };

    // ---------------------------------------------------------
    // 1. DEEP SPACE BACKGROUND
    // ---------------------------------------------------------

    for i in 0..650 {
        let seed = i as f64;

        let x = noise(seed * 12.31 + 1.7) * w as f64;
        let y = noise(seed * 7.73 + 8.4) * h as f64;

        let twinkle = (t * (0.7 + noise(seed) * 2.0) + seed).sin();
        let brightness = (65.0 + noise(seed * 3.1) * 120.0
            + twinkle * 30.0)
            .clamp(0.0, 255.0) as u8;

        let color = if i % 11 == 0 {
            Color::Rgb(brightness, brightness / 2, brightness)
        } else if i % 7 == 0 {
            Color::Rgb(brightness / 3, brightness / 2, brightness)
        } else {
            Color::Rgb(brightness / 3, brightness / 3, brightness / 2)
        };

        plot(canvas, w, h, x as i32, y as i32, color);
    }

    // ---------------------------------------------------------
    // 2. NEBULA CLOUDS
    // ---------------------------------------------------------

    for cloud in 0..7 {
        let seed = cloud as f64;
        let angle = seed * 2.399 + t * 0.025;
        let distance = scale * (0.55 + noise(seed * 8.3) * 0.75);

        let cloud_x = cx + angle.cos() * distance;
        let cloud_y = cy + angle.sin() * distance * 0.5;

        for p in 0..140 {
            let n = p as f64 + seed * 1000.0;
            let a = noise(n * 4.7) * tau;
            let r = noise(n * 9.1) * scale * 0.18;

            let x = cloud_x + a.cos() * r;
            let y = cloud_y + a.sin() * r * 0.45;

            let b = (noise(n * 3.7) * 65.0) as u8;

            let color = match cloud % 3 {
                0 => Color::Rgb(b / 2, 8, b),
                1 => Color::Rgb(8, b / 3, b),
                _ => Color::Rgb(b, b / 4, 12),
            };

            plot(canvas, w, h, x as i32, y as i32, color);
        }
    }

    // ---------------------------------------------------------
    // 3. TUNNEL RINGS
    // ---------------------------------------------------------

    let num_rings = 28;
    let segments = 64;

    let mut rings: Vec<Vec<(f64, f64)>> = Vec::with_capacity(num_rings);

    for i in 0..num_rings {
        let phase = (i as f64 * 0.115 + t * speed * 0.16)
            .rem_euclid(1.0);

        let depth = 12.0 + phase * 210.0;

        let ring_pulse = 1.0
            + bass * 0.15 * (i as f64 * 0.8 - t * 5.0).sin();

        let mut points = Vec::with_capacity(segments);

        for j in 0..segments {
            let angle = j as f64 / segments as f64 * tau
                + rotation;

            let audio_wave = if freqs.is_empty() {
                0.0
            } else {
                freqs[j % freqs.len()].clamp(0.0, 1.0)
            };

            let wave = audio_wave * 0.22
                + (angle * 4.0 + t * 2.0).sin() * 0.035
                + (angle * 9.0 - t * 1.5).cos() * 0.018;

            let radius = (scale * 0.17 + audio_wave * scale * 0.12)
                * ring_pulse
                * (1.0 + wave);

            let point = project(angle, radius, depth);
            points.push(point);
        }

        rings.push(points);
    }

    // Draw rings and tunnel ribs.
    for i in 0..num_rings {
        let phase = i as f64 / num_rings as f64;
        let depth = 12.0 + phase * 210.0;

        let color = get_gradient(1.0 - phase);

        for j in 0..segments {
            let p1 = rings[i][j];
            let p2 = rings[i][(j + 1) % segments];

            draw_line(
                canvas, w, h,
                p1.0 as i32, p1.1 as i32,
                p2.0 as i32, p2.1 as i32,
                color,
            );

            // Metallic segmented ring highlights.
            if j % 4 == 0 {
                let glow = Color::Rgb(
                    70,
                    (100.0 + energy * 130.0) as u8,
                    255,
                );

                plot(canvas, w, h, p1.0 as i32, p1.1 as i32, glow);
            }

            // Longitudinal tunnel ribs.
            if i < num_rings - 1 && j % 2 == 0 {
                let next = rings[i + 1][j];

                let rib_color = Color::Rgb(
                    35,
                    (50.0 + energy * 70.0) as u8,
                    (110.0 + energy * 100.0) as u8,
                );

                draw_line(
                    canvas, w, h,
                    p1.0 as i32, p1.1 as i32,
                    next.0 as i32, next.1 as i32,
                    rib_color,
                );
            }
        }

        let _ = depth;
    }

    // ---------------------------------------------------------
    // 4. SPIRAL ENERGY STREAMS
    // ---------------------------------------------------------

    for arm in 0..6 {
        let arm_angle = arm as f64 * tau / 6.0;

        for i in 0..260 {
            let f = i as f64 / 260.0;

            let depth = 18.0 + f * 190.0;
            let angle = arm_angle + f * 8.0 - t * (0.7 + mid * 1.8);

            let radius = scale * (0.12 + f * 0.08)
                * (1.0 + bass * 0.18 * (t * 4.0 + f * 12.0).sin());

            let (x, y) = project(angle, radius, depth);

            let b = ((1.0 - f) * 220.0 + treble * 35.0)
                .clamp(0.0, 255.0) as u8;

            let color = if arm % 3 == 0 {
                Color::Rgb(b / 3, b / 2, b)
            } else if arm % 3 == 1 {
                Color::Rgb(b, b / 3, b)
            } else {
                Color::Rgb(b / 2, b, b)
            };

            plot(canvas, w, h, x as i32, y as i32, color);
        }
    }

    // ---------------------------------------------------------
    // 5. PARTICLE FLOW
    // ---------------------------------------------------------

    for i in 0..220 {
        let seed = i as f64;

        let angle = noise(seed * 17.3) * tau;
        let initial_depth = noise(seed * 9.1) * 210.0;

        let depth = 12.0
            + (initial_depth - t * speed * 16.0)
                .rem_euclid(210.0);

        let radius = scale * (0.13 + noise(seed * 4.7) * 0.13);

        let (x, y) = project(
            angle + t * (0.6 + mid),
            radius,
            depth,
        );

        let brightness = (
            100.0 + noise(seed * 2.7) * 130.0 + treble * 50.0
        )
            .clamp(0.0, 255.0) as u8;

        let color = Color::Rgb(
            brightness / 2,
            brightness / 2,
            brightness,
        );

        plot(canvas, w, h, x as i32, y as i32, color);

        // Particle trail.
        let (tx, ty) = project(
            angle + t * (0.6 + mid),
            radius,
            depth + 5.0,
        );

        draw_line(
            canvas, w, h,
            tx as i32, ty as i32,
            x as i32, y as i32,
            Color::Rgb(brightness / 4, brightness / 4, brightness / 2),
        );
    }

    // ---------------------------------------------------------
    // 6. ELECTRIC ARCS
    // ---------------------------------------------------------

    for arc in 0..18 {
        let seed = arc as f64;

        let angle = seed * tau / 18.0 + t * 1.8;
        let depth = 22.0 + noise(seed * 7.1) * 160.0;

        let mut previous: Option<(f64, f64)> = None;

        for step in 0..18 {
            let f = step as f64 / 18.0;

            let jitter = (noise(seed * 13.0 + step as f64 * 3.7) - 0.5)
                * (0.04 + treble * 0.15);

            let a = angle + jitter;
            let radius = scale * (0.12 + f * 0.07);

            let (x, y) = project(a, radius, depth);

            if let Some((px, py)) = previous {
                let color = Color::Rgb(
                    (80.0 + treble * 130.0) as u8,
                    (100.0 + treble * 100.0) as u8,
                    255,
                );

                draw_line(
                    canvas, w, h,
                    px as i32, py as i32,
                    x as i32, y as i32,
                    color,
                );
            }

            previous = Some((x, y));
        }
    }

    // ---------------------------------------------------------
    // 7. BASS SHOCKWAVE
    // ---------------------------------------------------------

    if bass > 0.08 {
        for wave in 0..3 {
            let phase = (t * (1.5 + bass * 3.0) + wave as f64 * 0.33)
                .rem_euclid(1.0);

            let radius = scale * (0.06 + phase * 0.22);

            for j in 0..180 {
                let angle = j as f64 / 180.0 * tau;

                let distortion = (angle * 7.0 + t * 4.0).sin()
                    * bass * 0.045;

                let r = radius * (1.0 + distortion);

                let x = cx + angle.cos() * r;
                let y = cy + angle.sin() * r * 0.72;

                let b = (bass * (1.0 - phase) * 210.0) as u8;

                plot(
                    canvas, w, h,
                    x as i32, y as i32,
                    Color::Rgb(b / 3, b / 2, b),
                );
            }
        }
    }

    // ---------------------------------------------------------
    // 8. CENTRAL HYPERDRIVE CORE
    // ---------------------------------------------------------

    let core_r = 5.0 + bass * 13.0 + mid * 4.0;
    let core_pulse = 1.0 + (t * 5.0).sin() * 0.08 + bass * 0.35;

    // Outer core halo.
    for ring in 0..5 {
        let r = core_r * (1.3 + ring as f64 * 0.7) * core_pulse;

        for j in 0..100 {
            let angle = j as f64 / 100.0 * tau + rotation;

            let x = cx + angle.cos() * r;
            let y = cy + angle.sin() * r * 0.72;

            let b = (90.0 + energy * 140.0 - ring as f64 * 12.0)
                .clamp(0.0, 255.0) as u8;

            plot(
                canvas, w, h,
                x as i32, y as i32,
                Color::Rgb(b / 3, b / 2, b),
            );
        }
    }

    // Bright central core.
    for j in 0..80 {
        let angle = j as f64 / 80.0 * tau;
        let r = core_r * core_pulse;

        let x = cx + angle.cos() * r;
        let y = cy + angle.sin() * r * 0.72;

        plot(
            canvas, w, h,
            x as i32, y as i32,
            Color::Rgb(220, 190, 255),
        );
    }

    plot(
        canvas, w, h,
        cx as i32, cy as i32,
        Color::Rgb(255, 255, 255),
    );
}

//===Варп прыжок====
pub fn draw_warp(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    bass: f64,
    treble: f64,
) {
    if w < 4 || h < 4 {
        return;
    }

    let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);
    let tau = std::f64::consts::PI * 2.0;

    let bass = bass.clamp(0.0, 1.0);
    let treble = treble.clamp(0.0, 1.0);

    let min_dim = w.min(h) as f64;
    let max_r = min_dim * 0.48;

    let max_z = 180.0;
    let fov = max_r * 1.8;

    let speed = 25.0 + bass * 180.0;
    let tunnel_width = 1.0 + bass * 0.22;

    // --------------------------------------------------
    // BACKGROUND: DEEP SPACE
    // --------------------------------------------------

    for i in 0..240 {
        let seed = i as f64;

        let angle = seed * 2.39996;
        let distance = (seed * 127.1).sin().abs();

        let radius = max_r * (0.2 + distance * 1.3);

        let drift = t * (0.015 + distance * 0.025);

        let x = cx + (angle + drift).cos() * radius;
        let y = cy + (angle + drift).sin() * radius * 0.55;

        let pulse = (t * 2.0 + seed).sin() * 0.5 + 0.5;

        if pulse > 0.65 {
            let color = if i % 3 == 0 {
                Color::Rgb(30, 90, 180)
            } else if i % 3 == 1 {
                Color::Rgb(80, 40, 150)
            } else {
                Color::Rgb(20, 120, 170)
            };

            plot(canvas, w, h, x as i32, y as i32, color);
        }
    }

    // --------------------------------------------------
    // NEBULA CLOUDS
    // --------------------------------------------------

    for cloud in 0..7 {
        let seed = cloud as f64;

        let angle = seed * tau / 7.0 + t * 0.08;
        let distance = max_r * (0.35 + (seed * 3.7).sin().abs() * 0.4);

        let cloud_x = cx + angle.cos() * distance;
        let cloud_y = cy + angle.sin() * distance * 0.5;

        for p in 0..90 {
            let q = p as f64;

            let a = q * 2.39996 + seed * 8.0;
            let r = (q * 17.31).fract().abs() * max_r * 0.15;

            let pulse = (t * 1.5 + q * 0.12 + seed).sin() * 0.5 + 0.5;

            let x = cloud_x + a.cos() * r;
            let y = cloud_y + a.sin() * r * 0.55;

            let color = if cloud % 3 == 0 {
                Color::Rgb(
                    (20.0 + pulse * 30.0) as u8,
                    (30.0 + pulse * 70.0) as u8,
                    (100.0 + pulse * 120.0) as u8,
                )
            } else if cloud % 3 == 1 {
                Color::Rgb(
                    (80.0 + pulse * 100.0) as u8,
                    (10.0 + pulse * 35.0) as u8,
                    (90.0 + pulse * 100.0) as u8,
                )
            } else {
                Color::Rgb(
                    (10.0 + pulse * 25.0) as u8,
                    (80.0 + pulse * 100.0) as u8,
                    (100.0 + pulse * 120.0) as u8,
                )
            };

            if pulse > 0.4 {
                plot(canvas, w, h, x as i32, y as i32, color);
            }
        }
    }

    // --------------------------------------------------
    // DISTORTED SPACETIME RINGS
    // --------------------------------------------------

    for ring in 0..12 {
        let phase = ring as f64 / 12.0;

        let z = 8.0 + phase * 145.0;
        let scale = fov / z;

        let radius = (scale * 0.42).min(max_r * 0.95);

        let rotation = t * (0.2 + phase * 0.3);

        for i in 0..180 {
            let a = i as f64 / 180.0 * tau + rotation;

            let distortion =
                (a * 7.0 + t * 2.0).sin() * bass * 0.08
                + (a * 13.0 - t * 3.0).cos() * treble * 0.035;

            let r = radius * (1.0 + distortion);

            let x = cx + a.cos() * r;
            let y = cy + a.sin() * r * 0.48;

            let brightness = (1.0 - phase) * 0.65;

            let color = Color::Rgb(
                (20.0 + brightness * 50.0) as u8,
                (60.0 + brightness * 100.0) as u8,
                (120.0 + brightness * 135.0) as u8,
            );

            plot(canvas, w, h, x as i32, y as i32, color);
        }
    }

    // --------------------------------------------------
    // MAIN STARFIELD
    // --------------------------------------------------

    for i in 0..520 {
        let seed = i as f64;

        let theta = seed * 2.39996;
        let radial = 0.15 + (seed * 17.31).fract().abs() * 1.8;

        let x3 = theta.cos() * radial;
        let y3 = theta.sin() * radial;

        let offset = (seed * 13.71) % max_z;

        let z = max_z - (t * speed + offset) % max_z;

        if z < 1.0 {
            continue;
        }

        let scale = fov / z;

        let px = cx + x3 * scale * tunnel_width;
        let py = cy + y3 * scale * tunnel_width * 0.52;

        // Trail projection.
        let trail_z = (z + speed * 0.11).min(max_z);
        let trail_scale = fov / trail_z;

        let trail_x = cx + x3 * trail_scale * tunnel_width;
        let trail_y = cy + y3 * trail_scale * tunnel_width * 0.52;

        let brightness = (1.0 - z / max_z).clamp(0.0, 1.0);

        let color = if z < 18.0 {
            if treble > 0.45 && i % 3 == 0 {
                Color::White
            } else {
                Color::Rgb(130, 240, 255)
            }
        } else if z < 55.0 {
            Color::Rgb(
                (50.0 + brightness * 70.0) as u8,
                (120.0 + brightness * 100.0) as u8,
                255,
            )
        } else if z < 110.0 {
            Color::Rgb(50, 80, 210)
        } else {
            Color::Rgb(20, 35, 100)
        };

        draw_line(
            canvas,
            w,
            h,
            trail_x as i32,
            trail_y as i32,
            px as i32,
            py as i32,
            color,
        );

        if brightness > 0.75 {
            plot(canvas, w, h, px as i32 + 1, py as i32, Color::White);
            plot(canvas, w, h, px as i32, py as i32 + 1, color);
        }

        plot(canvas, w, h, px as i32, py as i32, color);

        // Bright star flashes.
        if i % 13 == 0 && z < 65.0 {
            let flash = (t * 8.0 + seed).sin().abs();

            if flash > 0.45 {
                plot(canvas, w, h, px as i32 - 1, py as i32, Color::White);
                plot(canvas, w, h, px as i32 + 1, py as i32, Color::White);
            }
        }
    }

    // --------------------------------------------------
    // SPIRAL ENERGY STREAMS
    // --------------------------------------------------

    for stream in 0..8 {
        let base_angle = stream as f64 * tau / 8.0;

        let mut previous: Option<(i32, i32)> = None;

        for i in 0..160 {
            let p = i as f64 / 159.0;

            let r = max_r * (0.12 + p * 0.88);

            let angle = base_angle
                + p * tau * 1.8
                - t * (0.5 + bass * 1.8);

            let wave = (p * 20.0 + t * 3.0).sin()
                * (2.0 + bass * 8.0);

            let x = cx + angle.cos() * (r + wave);
            let y = cy + angle.sin() * (r + wave) * 0.48;

            let color = if stream % 3 == 0 {
                Color::Rgb(30, 130, 255)
            } else if stream % 3 == 1 {
                Color::Rgb(180, 40, 255)
            } else {
                Color::Rgb(20, 230, 220)
            };

            let point = (x as i32, y as i32);

            if let Some((px, py)) = previous {
                draw_line(canvas, w, h, px, py, point.0, point.1, color);
            }

            previous = Some(point);

            if i % 8 == 0 && treble > 0.25 {
                plot(
                    canvas,
                    w,
                    h,
                    point.0,
                    point.1,
                    Color::White,
                );
            }
        }
    }

    // --------------------------------------------------
    // ELECTRIC PARTICLES
    // --------------------------------------------------

    for i in 0..120 {
        let seed = i as f64;

        let angle = seed * 2.39996 + t * (0.8 + bass);
        let radius = max_r * (0.15 + (seed * 7.13).fract().abs() * 0.85);

        let pulse = (t * 5.0 + seed * 0.8).sin() * 0.5 + 0.5;

        let x = cx + angle.cos() * radius;
        let y = cy + angle.sin() * radius * 0.5;

        if pulse > 0.55 {
            let color = if i % 3 == 0 {
                Color::Rgb(100, 200, 255)
            } else if i % 3 == 1 {
                Color::Rgb(255, 70, 220)
            } else {
                Color::Rgb(80, 255, 220)
            };

            plot(canvas, w, h, x as i32, y as i32, color);

            if treble > 0.5 && pulse > 0.8 {
                plot(canvas, w, h, x as i32 + 1, y as i32, Color::White);
                plot(canvas, w, h, x as i32, y as i32 + 1, Color::White);
            }
        }
    }

    // --------------------------------------------------
    // BASS SHOCKWAVES
    // --------------------------------------------------

    if bass > 0.08 {
        for wave in 0..3 {
            let phase = (t * (1.0 + bass) + wave as f64 * 0.33).fract();

            let radius = max_r * (0.15 + phase * 0.9);

            for i in 0..200 {
                let a = i as f64 / 200.0 * tau;

                let distortion = (a * 9.0 + t * 5.0).sin()
                    * bass
                    * 5.0;

                let r = radius + distortion;

                let x = cx + a.cos() * r;
                let y = cy + a.sin() * r * 0.48;

                let brightness = (1.0 - phase) * bass;

                plot(
                    canvas,
                    w,
                    h,
                    x as i32,
                    y as i32,
                    Color::Rgb(
                        (30.0 + brightness * 80.0) as u8,
                        (100.0 + brightness * 100.0) as u8,
                        (180.0 + brightness * 75.0) as u8,
                    ),
                );
            }
        }
    }

    // --------------------------------------------------
    // CENTRAL WARP REACTOR
    // --------------------------------------------------

    let core_radius = 2.0 + bass * 7.0;

    for ring in 0..5 {
        let r = core_radius + ring as f64 * 2.8;

        for i in 0..100 {
            let a = i as f64 / 100.0 * tau + t * (1.0 + ring as f64 * 0.2);

            let distortion = (a * 6.0 + t * 4.0).sin()
                * bass
                * 2.0;

            let rr = r + distortion;

            let x = cx + a.cos() * rr;
            let y = cy + a.sin() * rr * 0.65;

            let color = if ring == 0 {
                Color::White
            } else {
                Color::Rgb(70, 180, 255)
            };

            plot(canvas, w, h, x as i32, y as i32, color);
        }
    }

    // Core glow.
    for y in -5..=5 {
        for x in -5..=5 {
            let dist = ((x * x + y * y) as f64).sqrt();

            if dist < core_radius {
                let color = if dist < core_radius * 0.4 {
                    Color::White
                } else {
                    Color::Rgb(100, 200, 255)
                };

                plot(
                    canvas,
                    w,
                    h,
                    cx as i32 + x,
                    cy as i32 + y,
                    color,
                );
            }
        }
    }

    plot(canvas, w, h, cx as i32, cy as i32, Color::White);
}
//===Океан====
pub fn draw_ocean(canvas: &mut [(u8, Color)], w: usize, h: usize, t: f64, bass: f64, mid: f64) {
    let cx = w as f64 / 2.0;
    let cy = h as f64 * 0.35; // Линия горизонта чуть выше середины
    let fov = 400.0; // Угол обзора (фокусное расстояние)

    let max_z = 40.0; // Глубина океана

    let mut prev_row: Vec<Option<(i32, i32)>> = vec![None; 80];

    for z_step in (0..40).rev() {
        let z = z_step as f64 + 1.0;

        let scale = fov / z;

        let mut current_row: Vec<Option<(i32, i32)>> = vec![None; 80];
        for x_step in 0..80 {
            let x = (x_step as f64 - 40.0) * 0.5;

            // Вычисляем высоту волны (шум)
            // Басы делают волны огромными, миды — более частыми
            let wave_freq = 0.5 + mid * 0.5;
            let wave = (x * wave_freq + t * 1.5).sin() * (z * 0.2 - t * 2.0).cos();

            let amplitude = (10.0 + bass * 40.0) * scale * 0.2;
            let y_offset = wave * amplitude;

            let px = cx + x * scale;
            let py = cy + (scale * 1.5) + y_offset;

            let px_i = px as i32;
            let py_i = py as i32;

            // Проверка границ
            if px_i >= 0 && px_i < w as i32 && py_i >= 0 && py_i < h as i32 {
                current_row[x_step] = Some((px_i, py_i));

                // Цвет: чем ближе (меньше Z), тем ярче. Градиент от синего к фиолетовому
                let depth_ratio = z / max_z;
                let col = get_gradient(1.0 - depth_ratio);

                if x_step > 0 {
                    if let Some((prev_px, prev_py)) = current_row[x_step - 1] {
                        draw_line(canvas, w, h, prev_px, prev_py, px_i, py_i, col);
                    }
                }

                if let Some((prev_px, prev_py)) = prev_row[x_step] {
                    let col_z = if bass > 0.6 {
                        Color::Rgb(200, 255, 255)
                    } else {
                        col
                    };
                    draw_line(canvas, w, h, prev_px, prev_py, px_i, py_i, col_z);
                }
            }
        }
        prev_row = current_row;
    }
}

//===Черная дыра====
pub fn draw_black_hole(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    bass: f64,
    mid: f64,
    treble: f64,
) {
    if w < 10 || h < 6 {
        return;
    }

    let bass = bass.clamp(0.0, 1.0);
    let mid = mid.clamp(0.0, 1.0);
    let treble = treble.clamp(0.0, 1.0);

    let cx = w as f64 * 0.5;
    let cy = h as f64 * 0.5;

    let scale = h.min(w) as f64 * 0.43;
    let pulse = bass.powf(1.4);

    let horizon = scale * (0.105 + pulse * 0.025);
    let photon_radius = horizon * 1.55;
    let disk_inner = horizon * 1.65;
    let disk_outer = scale * (0.83 + pulse * 0.08);

    let rotation = t * (0.35 + mid * 0.45);
    let disk_tilt: f64 = 0.30;

    let noise = |n: f64| -> f64 {
        let v = (n.sin() * 43758.5453).abs();
        v.fract()
    };

    let project = |x: f64, y: f64| -> (f64, f64) {
        (
            cx + x,
            cy + y * disk_tilt,
        )
    };

    // ---------------------------------------------------------
    // 1. DEEP SPACE BACKGROUND
    // ---------------------------------------------------------

    for i in 0..850 {
        let seed = i as f64;

        let sx = noise(seed * 12.31 + 1.7) * w as f64;
        let sy = noise(seed * 7.73 + 8.4) * h as f64;

        let distance = ((sx - cx).powi(2) + (sy - cy).powi(2)).sqrt();

        // Faint gravitationally distorted background.
        let brightness = if distance < scale * 1.8 {
            70.0 + noise(seed * 3.1) * 90.0
        } else {
            100.0 + noise(seed * 3.1) * 130.0
        };

        let twinkle = (t * (0.7 + noise(seed) * 1.8) + seed).sin();
        let b = (brightness + twinkle * 25.0) as u8;

        let color = if i % 13 == 0 {
            Color::Rgb(b / 2, b / 2, b)
        } else if i % 7 == 0 {
            Color::Rgb(b / 2, b / 3, b)
        } else {
            Color::Rgb(b / 3, b / 3, b / 2)
        };

        plot_f64(canvas, w, h, sx, sy, color);
    }

    // ---------------------------------------------------------
    // 2. DISTANT NEBULA CLOUDS
    // ---------------------------------------------------------

    for cloud in 0..9 {
        let seed = cloud as f64;

        let angle = seed * 2.399 + t * 0.018;
        let distance = scale * (0.75 + noise(seed * 8.3) * 0.95);

        let cloud_x = cx + angle.cos() * distance;
        let cloud_y = cy + angle.sin() * distance * 0.55;

        for p in 0..180 {
            let n = p as f64 + seed * 1000.0;

            let a = noise(n * 4.7) * std::f64::consts::TAU;
            let r = noise(n * 9.1) * scale * 0.24;

            let x = cloud_x + a.cos() * r;
            let y = cloud_y + a.sin() * r * 0.45;

            let brightness = (noise(n * 3.7) * 75.0) as u8;

            let color = if cloud % 3 == 0 {
                Color::Rgb(brightness / 2, 10, brightness)
            } else if cloud % 3 == 1 {
                Color::Rgb(10, brightness / 3, brightness)
            } else {
                Color::Rgb(brightness, brightness / 4, 15)
            };

            plot_f64(canvas, w, h, x, y, color);
        }
    }

    // ---------------------------------------------------------
    // 3. GRAVITATIONAL LENSING / PHOTON RING
    // ---------------------------------------------------------

    for ring in 0..7 {
        let r = photon_radius * (0.83 + ring as f64 * 0.105);
        let segments = 260;

        for i in 0..segments {
            let a = i as f64 / segments as f64
                * std::f64::consts::TAU;

            let distortion = (a * 3.0 + t * 0.5).sin() * 0.025
                + (a * 7.0 - t * 0.8).cos() * 0.012;

            let x = a.cos() * r * (1.0 + distortion);
            let y = a.sin() * r * (1.0 + distortion);

            let brightness = (80.0
                + (a * 5.0 + t).sin().abs() * 130.0
                + pulse * 35.0) as u8;

            let color = if ring < 2 {
                Color::Rgb(brightness, brightness / 2, brightness / 5)
            } else {
                Color::Rgb(
                    brightness / 4,
                    brightness / 3,
                    brightness,
                )
            };

            plot_f64(canvas, w, h, cx + x, cy + y, color);
        }
    }

    // ---------------------------------------------------------
    // 4. ACCRETION DISK
    // ---------------------------------------------------------

    for particle in 0..3600 {
        let seed = particle as f64;

        let radial = noise(seed * 13.17 + 5.0);
        let angle_random = noise(seed * 7.71 + 2.0);

        let radius = disk_inner
            + radial * (disk_outer - disk_inner);

        let orbital_speed = 1.7 / (radius / horizon).sqrt();

        let angle = angle_random * std::f64::consts::TAU
            + rotation
            - t * orbital_speed;

        let turbulence = (angle * 8.0 + t * 2.0).sin() * 0.025
            + (seed * 0.17 + t).sin() * 0.012;

        let radius = radius * (1.0 + turbulence);

        let x = angle.cos() * radius;
        let y = angle.sin() * radius;

        let (px, py) = project(x, y);

        // Doppler-like brightness: approaching side is brighter.
        let doppler = (1.0 + angle.cos() * 0.75).clamp(0.15, 1.8);

        let inner_heat = 1.0 - radial;
        let turbulence_light = (angle * 12.0 + t * 3.0).sin().abs();

        let intensity = (
            (80.0
                + inner_heat * 120.0
                + turbulence_light * 45.0
                + mid * 45.0)
                * doppler
        )
            .clamp(20.0, 255.0) as u8;

        let color = if intensity > 210 {
            Color::Rgb(255, 235, 190)
        } else if intensity > 155 {
            Color::Rgb(255, intensity, intensity / 3)
        } else if intensity > 100 {
            Color::Rgb(intensity, intensity / 3, 30)
        } else {
            Color::Rgb(
                intensity / 4,
                intensity / 5,
                intensity / 2,
            )
        };

        plot_f64(canvas, w, h, px, py, color);

        // Short curved plasma trails.
        if particle % 3 == 0 {
            let trail_angle = angle + orbital_speed * 0.09;
            let trail_radius = radius * 0.985;

            let (tx, ty) = project(
                trail_angle.cos() * trail_radius,
                trail_angle.sin() * trail_radius,
            );

            let trail_color = Color::Rgb(
                intensity / 2,
                intensity / 5,
                intensity / 8,
            );

            draw_line_f64(canvas, w, h, px, py, tx, ty, trail_color);
        }
    }

    // ---------------------------------------------------------
    // 5. SPIRAL PLASMA STREAMS
    // ---------------------------------------------------------

    for arm in 0..5 {
        let arm_angle = arm as f64
            * std::f64::consts::TAU / 5.0;

        for i in 0..220 {
            let f = i as f64 / 220.0;

            let radius = disk_inner * 1.15
                + f * (disk_outer - disk_inner * 1.15);

            let angle = arm_angle
                + f * 5.5
                - t * (0.5 + mid * 0.7);

            let wobble = (f * 24.0 + t * 2.0).sin() * 0.025;

            let x = angle.cos() * radius * (1.0 + wobble);
            let y = angle.sin() * radius * (1.0 + wobble);

            let (px, py) = project(x, y);

            let intensity = (
                (1.0 - f) * 190.0
                    + (t * 3.0 + f * 20.0).sin().abs() * 55.0
            ) as u8;

            let color = Color::Rgb(
                intensity,
                intensity / 3,
                intensity / 5,
            );

            plot_f64(canvas, w, h, px, py, color);
        }
    }

    // ---------------------------------------------------------
    // 6. STARS FALLING INTO THE BLACK HOLE
    // ---------------------------------------------------------

    for star in 0..115 {
        let seed = star as f64;

        let initial_angle = noise(seed * 17.31 + 4.0)
            * std::f64::consts::TAU;

        let initial_radius = scale
            * (0.85 + noise(seed * 9.13) * 1.15);

        // Each star has its own orbital speed and starting phase.
        let speed = 0.12
            + noise(seed * 5.37) * 0.16
            + bass * 0.12;

        let phase = (t * speed + noise(seed * 3.91) * 12.0)
            .rem_euclid(12.0);

        let progress = phase / 12.0;

        // Spiral inward, accelerating near the event horizon.
        let radius = initial_radius
            * (1.0 - progress).powf(1.35)
            + horizon * 1.15;

        let angle = initial_angle
            + progress * 5.5
            + t * speed * 0.35;

        let x = angle.cos() * radius;
        let y = angle.sin() * radius;

        let (sx, sy) = project(x, y);

        // Stars stretch into curved tails as they accelerate.
        let tail_length = radius
            * (0.035 + progress * 0.16)
            * (1.0 + bass * 0.8);

        let tail_angle = angle - 0.45 - progress * 0.8;

        let tx = (angle - 0.12).cos() * (radius + tail_length);
        let ty = (angle - 0.12).sin() * (radius + tail_length);

        let (tx, ty) = project(tx, ty);

        let brightness = (
            150.0
                + progress * 105.0
                + (t * 5.0 + seed).sin().abs() * 40.0
        )
            .clamp(0.0, 255.0) as u8;

        let star_color = if progress > 0.72 {
            Color::Rgb(255, brightness / 2, 70)
        } else {
            Color::Rgb(
                brightness / 2,
                brightness / 2,
                brightness,
            )
        };

        // A star disappears behind the event horizon.
        if radius > horizon * 1.12 {
            let tail_color = Color::Rgb(
                brightness / 4,
                brightness / 5,
                brightness / 3,
            );

            draw_line_f64(
                canvas,
                w,
                h,
                tx,
                ty,
                sx,
                sy,
                tail_color,
            );

            plot_f64(canvas, w, h, sx, sy, star_color);

            // Brighter star core.
            if star % 4 == 0 {
                plot_f64(
                    canvas,
                    w,
                    h,
                    sx + 0.5,
                    sy,
                    Color::Rgb(255, 255, 220),
                );
            }
        }

        let _ = tail_angle;
    }

    // ---------------------------------------------------------
    // 7. GRAVITATIONALLY STRETCHED LIGHT ARCS
    // ---------------------------------------------------------

    for arc in 0..12 {
        let seed = arc as f64;

        let start = seed * 0.51 + t * 0.025;
        let length = 0.65 + noise(seed * 4.7) * 1.1;

        for i in 0..100 {
            let f = i as f64 / 100.0;
            let angle = start + f * length;

            let radius = photon_radius
                * (1.05 + (angle * 3.0 + t).sin() * 0.035);

            let x = angle.cos() * radius;
            let y = angle.sin() * radius;

            let intensity = (
                (1.0 - f * 0.4) * 180.0
                    + treble * 60.0
            ) as u8;

            plot_f64(
                canvas,
                w,
                h,
                cx + x,
                cy + y,
                Color::Rgb(
                    intensity / 3,
                    intensity / 2,
                    intensity,
                ),
            );
        }
    }

    // ---------------------------------------------------------
    // 8. EVENT HORIZON
    // ---------------------------------------------------------

    // Completely dark center.
    for y in -(horizon as i32 + 2)..=(horizon as i32 + 2) {
        for x in -(horizon as i32 + 2)..=(horizon as i32 + 2) {
            let distance = ((x * x + y * y) as f64).sqrt();

            if distance <= horizon {
                plot_f64(
                    canvas,
                    w,
                    h,
                    cx + x as f64,
                    cy + y as f64,
                    Color::Rgb(0, 0, 0),
                );
            }
        }
    }

    // Thin, glowing photon boundary.
    for i in 0..360 {
        let angle = i as f64 / 360.0
            * std::f64::consts::TAU;

        let distortion = (angle * 5.0 + t).sin() * 0.025;

        let r = horizon * (1.08 + distortion);

        let x = angle.cos() * r;
        let y = angle.sin() * r;

        let intensity = (
            145.0
                + (angle * 4.0 + t * 1.4).sin().abs() * 110.0
                + pulse * 30.0
        )
            .clamp(0.0, 255.0) as u8;

        plot_f64(
            canvas,
            w,
            h,
            cx + x,
            cy + y,
            Color::Rgb(intensity, intensity / 2, intensity / 5),
        );
    }

    // ---------------------------------------------------------
    // 9. BASS GRAVITY WAVE
    // ---------------------------------------------------------

    if pulse > 0.08 {
        for ring in 0..3 {
            let radius = horizon * (2.5 + ring as f64 * 1.5)
                + pulse * scale * 0.12;

            for i in 0..180 {
                let angle = i as f64 / 180.0
                    * std::f64::consts::TAU;

                let distortion = (angle * 6.0 + t * 2.0).sin()
                    * pulse
                    * 0.025;

                let x = angle.cos() * radius * (1.0 + distortion);
                let y = angle.sin() * radius * (1.0 + distortion);

                let brightness = (pulse * 100.0) as u8;

                plot_f64(
                    canvas,
                    w,
                    h,
                    cx + x,
                    cy + y,
                    Color::Rgb(
                        brightness / 3,
                        brightness / 2,
                        brightness,
                    ),
                );
            }
        }
    }
}

pub fn draw_cosmic_pulse(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    bass: f64,
    mid: f64,
    treble: f64,
) {
    if w < 4 || h < 4 {
        return;
    }

    let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);

    let bass = bass.clamp(0.0, 1.0);
    let mid = mid.clamp(0.0, 1.0);
    let treble = treble.clamp(0.0, 1.0);

    let size = w.min(h) as f64 * 0.43;

    // Strong bass response
    let pulse = bass.powf(0.65);
    let core_radius = size * (0.12 + pulse * 0.16);

    let project = |x: f64, y: f64, z: f64| -> (i32, i32, f64) {
        let (rx, ry, rz) = rotate_3d(
            x, y, z,
            t * 0.35,
            t * 0.55 + mid * 0.7,
        );

        let scale = 380.0 / (380.0 + rz + size);
        let depth = ((rz + size) / (size * 2.0)).clamp(0.0, 1.0);

        (
            (cx + rx * scale) as i32,
            (cy + ry * scale) as i32,
            depth,
        )
    };

    // -----------------------------------------------
    // 1. CENTRAL ENERGY CORE
    // -----------------------------------------------

    for ring in 0..8 {
        let rf = ring as f64;
        let radius = core_radius * (0.25 + rf * 0.14);

        let mut previous = None;

        for i in 0..=96 {
            let angle = i as f64 / 96.0
                * std::f64::consts::TAU;

            let wave = (angle * 8.0 + t * 5.0).sin();
            let r = radius * (1.0 + wave * bass * 0.16);

            let x = r * angle.cos();
            let y = r * angle.sin();

            let (px, py, depth) = project(x, y, 0.0);

            if let Some((ox, oy)) = previous {
                let color = if ring < 2 || treble > 0.8 {
                    Color::White
                } else {
                    get_gradient(0.55 + depth * 0.4)
                };

                draw_line(
                    canvas, w, h,
                    ox, oy, px, py, color,
                );
            }

            previous = Some((px, py));
        }
    }

    // -----------------------------------------------
    // 2. RADIAL ENERGY RAYS
    // -----------------------------------------------

    let rays = 96;

    for i in 0..rays {
        let fi = i as f64;
        let angle = fi / rays as f64
            * std::f64::consts::TAU
            + t * 0.12;

        let harmonic = (angle * 12.0 + t * 2.5).sin();
        let bass_peak = (angle * 6.0 - t * 1.5).cos();

        let inner = core_radius * 1.15;

        let outer = size * (
            0.45
                + harmonic.abs() * 0.18
                + bass_peak.abs() * pulse * 0.55
                + treble * 0.12
        );

        let x1 = cx + angle.cos() * inner;
        let y1 = cy + angle.sin() * inner;

        let x2 = cx + angle.cos() * outer;
        let y2 = cy + angle.sin() * outer;

        let color = if bass > 0.7 && i % 2 == 0 {
            Color::White
        } else if i % 3 == 0 {
            get_gradient(0.9)
        } else {
            get_gradient(0.45)
        };

        draw_line(
            canvas, w, h,
            x1 as i32, y1 as i32,
            x2 as i32, y2 as i32,
            color,
        );

        // Secondary ray detail
        if i % 2 == 0 {
            let middle = (inner + outer) * 0.5;

            let px = cx + angle.cos() * middle;
            let py = cy + angle.sin() * middle;

            plot(
                canvas, w, h,
                px as i32, py as i32,
                Color::Rgb(180, 190, 255),
            );
        }
    }

    // -----------------------------------------------
    // 3. BASS SHOCKWAVES
    // -----------------------------------------------

    for wave in 0..5 {
        let wf = wave as f64;

        let phase = (t * 1.8 - wf * 0.65).rem_euclid(1.0);

        let radius = size * (0.25 + phase * 1.1)
            * (1.0 + pulse * 0.25);

        let alpha = (1.0 - phase).clamp(0.0, 1.0);

        let mut previous = None;

        for i in 0..=160 {
            let angle = i as f64 / 160.0
                * std::f64::consts::TAU;

            let distortion =
            (angle * 8.0 + t * 3.0).sin() * bass * 0.08
            + (angle * 13.0 - t * 2.0).cos() * mid * 0.035;

            let r = radius * (1.0 + distortion);

            let x = cx + angle.cos() * r;
            let y = cy + angle.sin() * r * 0.72;

            let px = x as i32;
            let py = y as i32;

            if let Some((ox, oy)) = previous {
                let color = if bass > 0.45 && alpha > 0.45 {
                    Color::Rgb(
                        (100.0 + alpha * 120.0) as u8,
                        (80.0 + alpha * 100.0) as u8,
                        255,
                    )
                } else {
                    get_gradient(alpha * 0.7)
                };

                draw_line(
                    canvas, w, h,
                    ox, oy, px, py, color,
                );
            }

            previous = Some((px, py));
        }
    }

    // -----------------------------------------------
    // 4. ROTATING ENERGY ORBITS
    // -----------------------------------------------

    for orbit in 0..4 {
        let of = orbit as f64;

        let radius = size * (0.38 + of * 0.17);

        let tilt: f64 = match orbit {
            0 => 0.2,
            1 => 0.55,
            2 => 1.0,
            _ => 1.4,
        };

        let mut previous = None;

        for i in 0..=144 {
            let angle = i as f64 / 144.0
                * std::f64::consts::TAU
                + t * (0.3 + of * 0.12);

            let deformation = (
                angle * 7.0 + t * 2.0
            ).sin() * bass * 0.09;

            let r = radius * (1.0 + deformation);

            let x = r * angle.cos();
            let y = r * angle.sin() * tilt.cos();
            let z = r * angle.sin() * tilt.sin();

            let (px, py, depth) = project(x, y, z);

            if let Some((ox, oy)) = previous {
                let color = if treble > 0.65 && i % 8 == 0 {
                    Color::White
                } else {
                    get_gradient(depth)
                };

                draw_line(
                    canvas, w, h,
                    ox, oy, px, py, color,
                );
            }

            previous = Some((px, py));
        }
    }

    
    // --------------------------------------------------
    // DEEP COSMOS BACKGROUND
    // --------------------------------------------------

    // Deterministic noise
    let noise = |n: f64| -> f64 {
        let v = (n.sin() * 43758.5453).abs();
        v.fract()
    };

    // 1. Distant star field
    for i in 0..1100 {
        let fi = i as f64;

        let sx = noise(fi * 12.71 + 4.0);
        let sy = noise(fi * 7.31 + 19.0);

        let x = (sx * w as f64) as i32;
        let y = (sy * h as f64) as i32;

        let twinkle = (t * (0.4 + noise(fi) * 2.5)
            + fi * 4.1).sin();

        let brightness = (twinkle * 0.5 + 0.5)
            * noise(fi + 200.0);

        let color = if brightness > 0.96 {
            Color::Rgb(225, 235, 255)
        } else if brightness > 0.8 {
            Color::Rgb(125, 155, 220)
        } else if brightness > 0.55 {
            Color::Rgb(65, 85, 145)
        } else {
            Color::Rgb(25, 32, 65)
        };

        plot(canvas, w, h, x, y, color);

        if brightness > 0.97 {
            draw_line(
                canvas, w, h,
                x - 2, y, x + 2, y,
                Color::Rgb(70, 90, 155),
            );

            draw_line(
                canvas, w, h,
                x, y - 2, x, y + 2,
                Color::Rgb(70, 90, 155),
            );
        }
    }

    // 2. Volumetric nebula clouds
    for cloud in 0..12 {
        let cf = cloud as f64;

        let center_angle = cf * 2.399;
        let center_distance = size * (0.7 + noise(cf + 50.0) * 0.9);

        let cloud_x = cx + center_angle.cos() * center_distance;
        let cloud_y = cy + center_angle.sin() * center_distance * 0.7;

        let cloud_size = size * (0.18 + noise(cf + 80.0) * 0.22);

        for i in 0..550 {
            let fi = i as f64;

            let angle = fi * 2.399 + cf * 1.7;
            let radius = noise(fi * 1.71 + cf * 300.0).sqrt()
                * cloud_size;

            let drift = t * 0.018 * (cf % 3.0 + 1.0);

            let x = cloud_x + (angle + drift).cos() * radius;
            let y = cloud_y + (angle + drift).sin() * radius * 0.7;

            let density = (1.0 - radius / cloud_size).clamp(0.0, 1.0);
            let turbulence = (angle * 4.0 + t * 0.15).sin().abs();

            let intensity = density * (0.35 + turbulence * 0.65);

            let color = match cloud as usize % 4 {
                0 => Color::Rgb(
                    (12.0 + intensity * 40.0) as u8,
                    (8.0 + intensity * 15.0) as u8,
                    (35.0 + intensity * 85.0) as u8,
                ),
                1 => Color::Rgb(
                    (30.0 + intensity * 55.0) as u8,
                    (8.0 + intensity * 15.0) as u8,
                    (35.0 + intensity * 65.0) as u8,
                ),
                2 => Color::Rgb(
                    (5.0 + intensity * 15.0) as u8,
                    (20.0 + intensity * 40.0) as u8,
                    (45.0 + intensity * 90.0) as u8,
                ),
                _ => Color::Rgb(
                    (25.0 + intensity * 45.0) as u8,
                    (15.0 + intensity * 25.0) as u8,
                    (55.0 + intensity * 85.0) as u8,
                ),
            };

            plot(canvas, w, h, x as i32, y as i32, color);
        }
    }

    // 3. Spiral galaxies
    for galaxy in 0..3 {
        let gf = galaxy as f64;

        let angle = gf * 2.1 + 1.0;
        let distance = size * (1.25 + gf * 0.35);

        let gx = cx + angle.cos() * distance;
        let gy = cy + angle.sin() * distance * 0.7;

        let galaxy_size = size * (0.18 + gf * 0.035);

        for i in 0..380 {
            let fi = i as f64;

            let arm = (i % 2) as f64;
            let radius = noise(fi * 1.37 + gf * 80.0).sqrt()
                * galaxy_size;

            let spiral = radius * 0.045
                + arm * std::f64::consts::PI
                + t * 0.025;

            let x = gx + spiral.cos() * radius;
            let y = gy + spiral.sin() * radius * 0.65;

            let brightness = (1.0 - radius / galaxy_size).clamp(0.0, 1.0);

            let color = if brightness > 0.7 {
                Color::Rgb(115, 105, 190)
            } else if brightness > 0.35 {
                Color::Rgb(65, 65, 135)
            } else {
                Color::Rgb(30, 40, 85)
            };

            plot(canvas, w, h, x as i32, y as i32, color);
        }
    }

    // 4. Cosmic dust lanes
    for lane in 0..8 {
        let lf = lane as f64;

        let angle = lf * 0.785 + t * 0.008;
        let mut previous = None;

        for i in 0..240 {
            let fi = i as f64 / 240.0;

            let radius = size * (0.65 + fi * 1.5);

            let wave = (fi * 30.0 + t * 0.15 + lf).sin()
                * size * 0.07;

            let x = cx + angle.cos() * radius
                + wave * angle.sin();

            let y = cy + angle.sin() * radius * 0.65
                + wave * angle.cos();

            let px = x as i32;
            let py = y as i32;

            if let Some((ox, oy)) = previous {
                let color = if lane % 2 == 0 {
                    Color::Rgb(35, 35, 85)
                } else {
                    Color::Rgb(55, 25, 80)
                };

                draw_line(
                    canvas, w, h,
                    ox, oy, px, py, color,
                );
            }

            previous = Some((px, py));
        }
    }

    // 5. Asteroid particles
    for i in 0..160 {
        let fi = i as f64;

        let angle = noise(fi * 3.7) * std::f64::consts::TAU;
        let radius = size * (1.0 + noise(fi * 8.1) * 1.1);

        let drift = t * (0.015 + noise(fi) * 0.035);

        let x = cx + (angle + drift).cos() * radius;
        let y = cy + (angle + drift).sin() * radius * 0.75;

        let color = if i % 7 == 0 {
            Color::Rgb(105, 95, 155)
        } else if i % 3 == 0 {
            Color::Rgb(55, 65, 115)
        } else {
            Color::Rgb(30, 40, 75)
        };

        plot(canvas, w, h, x as i32, y as i32, color);
    }


    // -----------------------------------------------
    // 6. BASS IMPACT FLASH
    // -----------------------------------------------

    if bass > 0.65 {
        let flash = ((bass - 0.65) / 0.35).clamp(0.0, 1.0);

        for i in 0..32 {
            let angle = i as f64 / 32.0
                * std::f64::consts::TAU;

            let radius = core_radius * (1.4 + flash * 0.8);

            let x = cx + angle.cos() * radius;
            let y = cy + angle.sin() * radius;

            plot(
                canvas, w, h,
                x as i32, y as i32,
                Color::Rgb(
                    (180.0 + flash * 75.0) as u8,
                    (190.0 + flash * 65.0) as u8,
                    255,
                ),
            );
        }
    }
}

pub fn draw_heart(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    bass: f64,
    mid: f64,
    treble: f64,
) {
    if w < 4 || h < 4 {
        return;
    }

    let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);

    let bass = bass.clamp(0.0, 1.0);
    let mid = mid.clamp(0.0, 1.0);
    let treble = treble.clamp(0.0, 1.0);

    let size = (w.min(h) as f64 * 0.39).max(2.0);

    let pulse = 1.0
        + bass * 0.075
        + (t * 2.0).sin() * 0.018
        + (t * 4.0).sin() * mid * 0.012;

    let hash = |n: f64| -> f64 {
        let v = (n * 127.1 + 311.7).sin() * 43758.5453;
        v - v.floor()
    };

    for layer in 0..9 {
        let lf = layer as f64;

        for i in 0..420 {
            let fi = i as f64;

            let angle = hash(fi * 1.37 + lf * 91.0)
                * std::f64::consts::TAU;

            let radius = size * (
                0.65 + hash(fi * 2.71 + lf * 17.0) * 1.45
            );

            let drift = t * (0.025 + lf * 0.004);

            let wave = (angle * 3.0 + t * 0.25 + lf).sin();

            let x = cx + (angle + drift).cos() * radius
                + wave * size * 0.08;

            let y = cy + (angle + drift).sin() * radius * 0.85;

            let intensity = (
                hash(fi + lf * 500.0) * 0.55
                + wave.abs() * 0.45
            ).clamp(0.0, 1.0);

            let color = match layer % 6 {
                0 => Color::Rgb(
                    (65.0 + intensity * 120.0) as u8,
                    (8.0 + intensity * 35.0) as u8,
                    (65.0 + intensity * 100.0) as u8,
                ),
                1 => Color::Rgb(
                    (105.0 + intensity * 130.0) as u8,
                    (12.0 + intensity * 35.0) as u8,
                    (90.0 + intensity * 100.0) as u8,
                ),
                2 => Color::Rgb(
                    (45.0 + intensity * 80.0) as u8,
                    (25.0 + intensity * 50.0) as u8,
                    (120.0 + intensity * 110.0) as u8,
                ),
                3 => Color::Rgb(
                    (150.0 + intensity * 100.0) as u8,
                    (25.0 + intensity * 65.0) as u8,
                    (90.0 + intensity * 100.0) as u8,
                ),
                4 => Color::Rgb(
                    (35.0 + intensity * 65.0) as u8,
                    (35.0 + intensity * 70.0) as u8,
                    (120.0 + intensity * 120.0) as u8,
                ),
                _ => Color::Rgb(
                    (110.0 + intensity * 100.0) as u8,
                    (35.0 + intensity * 80.0) as u8,
                    (105.0 + intensity * 100.0) as u8,
                ),
            };

            plot(canvas, w, h, x as i32, y as i32, color);
        }
    }

    for i in 0..1100 {
        let fi = i as f64;

        let x = (hash(fi * 1.37 + 10.0) * w as f64) as i32;
        let y = (hash(fi * 2.71 + 50.0) * h as f64) as i32;

        let twinkle = (t * (0.8 + hash(fi) * 2.5)
            + fi * 3.1).sin();

        let brightness = (twinkle * 0.5 + 0.5)
            * (0.45 + hash(fi + 100.0) * 0.55);

        let color = if brightness > 0.94 {
            Color::Rgb(255, 245, 255)
        } else if brightness > 0.82 {
            Color::Rgb(255, 155, 210)
        } else if brightness > 0.65 {
            Color::Rgb(180, 100, 230)
        } else if brightness > 0.45 {
            Color::Rgb(90, 75, 160)
        } else {
            Color::Rgb(45, 45, 105)
        };

        plot(canvas, w, h, x, y, color);

        if brightness > 0.94 {
            plot(canvas, w, h, x - 1, y,
                Color::Rgb(180, 100, 180));
            plot(canvas, w, h, x + 1, y,
                Color::Rgb(180, 100, 180));
            plot(canvas, w, h, x, y - 1,
                Color::Rgb(180, 100, 180));
            plot(canvas, w, h, x, y + 1,
                Color::Rgb(180, 100, 180));
        }
    }

    for i in 0..24 {
        let fi = i as f64;

        let angle = hash(fi * 9.3) * std::f64::consts::TAU;
        let radius = size * (1.1 + hash(fi * 4.1) * 1.2);

        let x = cx + angle.cos() * radius;
        let y = cy + angle.sin() * radius * 0.85;

        let sparkle = (t * 1.8 + fi).sin().abs();

        let color = if sparkle > 0.75 {
            Color::Rgb(255, 220, 155)
        } else {
            Color::Rgb(255, 100, 180)
        };

        let px = x as i32;
        let py = y as i32;

        plot(canvas, w, h, px, py, color);

        if sparkle > 0.8 {
            draw_line(
                canvas, w, h,
                px - 2, py,
                px + 2, py,
                Color::Rgb(180, 90, 170),
            );
            draw_line(
                canvas, w, h,
                px, py - 2,
                px, py + 2,
                Color::Rgb(180, 90, 170),
            );
        }
    }

    for i in 0..12 {
        let fi = i as f64;

        let angle = fi * 2.399 + t * 0.12;
        let radius = size * (1.15 + hash(fi * 3.7) * 0.65);

        let hx = cx + angle.cos() * radius;
        let hy = cy + angle.sin() * radius * 0.85;

        let scale = 1.5 + hash(fi * 5.1) * 1.5;

        for step in 0..32 {
            let a = step as f64 / 32.0
                * std::f64::consts::TAU;

            let sx = 16.0 * a.sin().powi(3);
            let sy = 13.0 * a.cos()
                - 5.0 * (2.0 * a).cos()
                - 2.0 * (3.0 * a).cos()
                - (4.0 * a).cos();

            let x = hx + sx / 16.0 * scale;
            let y = hy - sy / 16.0 * scale;

            plot(
                canvas, w, h,
                x as i32, y as i32,
                Color::Rgb(255, 85, 155),
            );
        }
    }

    for i in 0..350 {
        let fi = i as f64;

        let angle = hash(fi * 2.13) * std::f64::consts::TAU;
        let radius = size * (0.95 + hash(fi * 3.7) * 0.75);

        let drift = t * (0.08 + hash(fi) * 0.15);

        let x = cx + (angle + drift).cos() * radius;
        let y = cy + (angle + drift).sin() * radius * 0.9;

        let brightness = (t * 1.4 + fi).sin().abs();

        let color = if brightness > 0.9 && treble > 0.2 {
            Color::Rgb(255, 110, 145)
        } else if i % 4 == 0 {
            Color::Rgb(100, 25, 55)
        } else {
            Color::Rgb(42, 15, 38)
        };

        plot(canvas, w, h, x as i32, y as i32, color);
    }

    let grid = 0.035;
    let mut index = 0.0;

    let mut gy = -1.15;

    while gy <= 1.15 {
        let mut gx = -1.15;

        while gx <= 1.15 {
            let x = gx;
            let y = gy;

            let a = x * x + y * y - 1.0;
            let equation = a * a * a - x * x * y * y * y;

            if equation <= 0.0 {
                let noise = hash(index * 1.73);

                let jitter_x = (noise - 0.5) * 0.018;
                let jitter_y = (hash(index * 2.91) - 0.5) * 0.018;

                let local_x = gx + jitter_x;
                let local_y = gy + jitter_y;

                let distance = (gx * gx + gy * gy).sqrt();

                let wave = (distance * 13.0 - t * 3.0
                    + (gx * 5.0).sin()).sin();

                let energy = (
                    0.55
                    + wave * 0.12
                    + noise * 0.22
                    + bass * 0.18
                ).clamp(0.0, 1.0);

                let px = cx
                    + local_x * size * 1.15 * pulse;

                let py = cy
                    - local_y * size * 1.05 * pulse;

                let color = if distance < 0.22 {
                    Color::Rgb(
                        255,
                        (110.0 + energy * 100.0) as u8,
                        (140.0 + energy * 110.0) as u8,
                    )
                } else if energy > 0.82 {
                    Color::Rgb(255, 65, 105)
                } else if energy > 0.60 {
                    Color::Rgb(
                        220,
                        (25.0 + energy * 35.0) as u8,
                        (65.0 + energy * 55.0) as u8,
                    )
                } else if energy > 0.40 {
                    Color::Rgb(155, 18, 53)
                } else {
                    Color::Rgb(85, 12, 42)
                };

                plot(
                    canvas,
                    w,
                    h,
                    px as i32,
                    py as i32,
                    color,
                );

                // Additional luminous particles.
                if noise > 0.91 {
                    plot(
                        canvas,
                        w,
                        h,
                        px as i32 + 1,
                        py as i32,
                        Color::Rgb(255, 95, 130),
                    );
                }

                // Bright center sparks.
                if distance < 0.32 && noise > 0.7 {
                    plot(
                        canvas,
                        w,
                        h,
                        px as i32,
                        py as i32 - 1,
                        Color::Rgb(255, 175, 190),
                    );
                }
            }

            gx += grid;
            index += 1.0;
        }

        gy += grid;
    }

    for layer in 0..4 {
        let lf = layer as f64;

        let scale = 1.0 + lf * 0.018;
        let mut previous: Option<(i32, i32)> = None;

        for i in 0..=500 {
            let angle = i as f64 / 500.0
                * std::f64::consts::TAU;

            // Parametric heart curve.
            let sx = 16.0 * angle.sin().powi(3);

            let sy = 13.0 * angle.cos()
                - 5.0 * (angle * 2.0).cos()
                - 2.0 * (angle * 3.0).cos()
                - (angle * 4.0).cos();

            let x = cx
                + sx / 17.0 * size * 1.15 * pulse * scale;

            let y = cy
                - sy / 17.0 * size * 1.05 * pulse * scale;

            let px = x as i32;
            let py = y as i32;

            if let Some((old_x, old_y)) = previous {
                let color = match layer {
                    0 => Color::Rgb(255, 90, 125),
                    1 => Color::Rgb(210, 35, 85),
                    2 => Color::Rgb(115, 15, 55),
                    _ => Color::Rgb(55, 10, 35),
                };

                if i % 2 == 0 || layer == 0 {
                    draw_line(
                        canvas,
                        w,
                        h,
                        old_x,
                        old_y,
                        px,
                        py,
                        color,
                    );
                }
            }

            previous = Some((px, py));
        }
    }

    for ring in 0..5 {
        let rf = ring as f64;

        let radius = size * (0.16 + rf * 0.105);
        let mut previous: Option<(i32, i32)> = None;

        for i in 0..=160 {
            let angle = i as f64 / 160.0
                * std::f64::consts::TAU;

            let distortion = (angle * 5.0 + t * 2.5).sin()
                * bass * 0.045;

            let wave = (angle * 8.0 - t * 3.0).sin()
                * mid * 0.025;

            let r = radius * (1.0 + distortion + wave);

            let x = cx + angle.cos() * r;
            let y = cy + angle.sin() * r * 0.8;

            let px = x as i32;
            let py = y as i32;

            if let Some((old_x, old_y)) = previous {
                let color = if ring == 0 {
                    Color::Rgb(255, 155, 175)
                } else if ring < 3 {
                    Color::Rgb(210, 40, 90)
                } else {
                    Color::Rgb(115, 15, 55)
                };

                draw_line(
                    canvas,
                    w,
                    h,
                    old_x,
                    old_y,
                    px,
                    py,
                    color,
                );
            }

            previous = Some((px, py));
        }
    }

    for orbit in 0..3 {
        let radius = size * (1.15 + orbit as f64 * 0.13);

        let tilt = match orbit {
            0 => 0.35,
            1 => 0.85,
            _ => 1.3,
        };

        let mut previous: Option<(i32, i32)> = None;

        for i in 0..=180 {
            let angle = i as f64 / 180.0
                * std::f64::consts::TAU;

            let wobble = (angle * 5.0 + t * 1.5).sin()
                * bass * 0.025;

            let r = radius * (1.0 + wobble);

            let x = cx + (angle + t * 0.08).cos() * r;
            let y = cy
                + (angle + t * 0.08).sin() * r * tilt;

            let px = x as i32;
            let py = y as i32;

            if let Some((old_x, old_y)) = previous {
                if i % 2 == 0 {
                    draw_line(
                        canvas,
                        w,
                        h,
                        old_x,
                        old_y,
                        px,
                        py,
                        Color::Rgb(65, 15, 48),
                    );
                }
            }

            previous = Some((px, py));
        }
    }

    for i in 0..55 {
        let fi = i as f64;

        let angle = fi * 2.399 + t * (0.3 + treble * 0.5);

        let radius = size * (
            0.9 + hash(fi * 1.7) * 0.75
        );

        let x = cx + angle.cos() * radius;
        let y = cy + angle.sin() * radius * 0.8;

        let pulse_spark = (t * 2.0 + fi).sin().abs();

        let px = x as i32;
        let py = y as i32;

        let color = if pulse_spark > 0.8 {
            Color::Rgb(255, 175, 195)
        } else if i % 3 == 0 {
            Color::Rgb(255, 55, 105)
        } else {
            Color::Rgb(130, 25, 65)
        };

        plot(canvas, w, h, px, py, color);

        if pulse_spark > 0.85 {
            draw_line(
                canvas,
                w,
                h,
                px - 2,
                py,
                px + 2,
                py,
                Color::Rgb(180, 45, 85),
            );

            draw_line(
                canvas,
                w,
                h,
                px,
                py - 2,
                px,
                py + 2,
                Color::Rgb(180, 45, 85),
            );
        }
    }

    let core_r = size * 0.12 * (1.0 + bass * 0.4);

    for ring in 0..8 {
        let rf = ring as f64;
        let radius = core_r * (0.15 + rf * 0.16);

        let mut previous: Option<(i32, i32)> = None;

        for i in 0..=80 {
            let angle = i as f64 / 80.0
                * std::f64::consts::TAU;

            let wave = (angle * 5.0 + t * 4.0).sin()
                * mid * 0.08;

            let r = radius * (1.0 + wave);

            let x = cx + r * angle.cos();
            let y = cy + r * angle.sin();

            let px = x as i32;
            let py = y as i32;

            if let Some((old_x, old_y)) = previous {
                let color = if ring < 2 || treble > 0.85 {
                    Color::Rgb(255, 210, 220)
                } else if ring < 5 {
                    Color::Rgb(255, 75, 125)
                } else {
                    Color::Rgb(180, 25, 80)
                };

                draw_line(
                    canvas,
                    w,
                    h,
                    old_x,
                    old_y,
                    px,
                    py,
                    color,
                );
            }

            previous = Some((px, py));
        }
    }

    for i in 0..16 {
        let fi = i as f64;

        let angle = fi * 2.399 + t * 0.7;
        let radius = size * (
            0.08 + hash(fi * 3.1) * 0.32
        );

        let x = cx + angle.cos() * radius;
        let y = cy + angle.sin() * radius;

        let brightness = (t * 2.5 + fi).sin().abs();

        let px = x as i32;
        let py = y as i32;

        let color = if brightness > 0.75 {
            Color::Rgb(255, 220, 230)
        } else {
            Color::Rgb(255, 95, 145)
        };

        plot(canvas, w, h, px, py, color);
    }

    let beat_phase = (t * 1.35).rem_euclid(1.0);
    let beat_a = (-((beat_phase - 0.08) / 0.035).powi(2)).exp();
    let beat_b = (-((beat_phase - 0.19) / 0.045).powi(2)).exp() * 0.72;
    let heartbeat = (beat_a + beat_b).clamp(0.0, 1.0);

    for ring in 0..3 {
        let phase = (t * 0.42 + ring as f64 * 0.333).fract();
        let radius = size * (0.18 + phase * 1.25);
        let alpha = (1.0 - phase) * (0.18 + bass * 0.48 + heartbeat * 0.22);
        let mut previous: Option<(i32, i32)> = None;

        for step in 0..=180 {
            let a = step as f64 / 180.0 * std::f64::consts::TAU;
            let wobble = (a * 7.0 + t * 2.0).sin() * (1.0 + mid) * 0.012;
            let r = radius * (1.0 + wobble);
            let x = cx + a.cos() * r;
            let y = cy + a.sin() * r * 0.72;
            let point = (x as i32, y as i32);

            if let Some((ox, oy)) = previous {
                if step % 2 == 0 {
                    let color = if ring == 0 {
                        Color::Rgb(255, 135, 205)
                    } else {
                        Color::Rgb(145, 55, 155)
                    };
                    if (step + ring * 11) % 5 != 0 {
                        draw_line(canvas, w, h, ox, oy, point.0, point.1, color);
                    }
                }
            }
            previous = Some(point);
        }
        let _ = alpha; // Интенсивность можно подключить, если plot поддерживает alpha
    }

    for i in 0..34 {
        let fi = i as f64;
        let seed = fi * 17.31;

        // Каждая частица имеет собственную скорость и фазу.
        let fall_speed = 0.10 + hash(seed + 2.0) * 0.24;
        let fall = (t * fall_speed + hash(seed + 3.0)).fract();
        let drift = (t * (0.55 + hash(seed + 4.0)) + seed).sin() * size * 0.10;

        let x = hash(seed + 5.0) * w as f64 + drift;
        let y = fall * h as f64;
        let rotation = t * 1.7 + seed;

        let petal_w = 1.0 + hash(seed + 6.0) * 2.0;
        let px = x + rotation.cos() * petal_w;
        let py = y + rotation.sin() * petal_w * 0.55;

        let color = if i % 3 == 0 {
            Color::Rgb(255, 150, 205)
        } else if i % 3 == 1 {
            Color::Rgb(225, 65, 145)
        } else {
            Color::Rgb(175, 55, 135)
        };

        plot(canvas, w, h, px as i32, py as i32, color);
        if i % 4 == 0 {
            plot(
                canvas, w, h,
                (px + 1.0) as i32, (py - 1.0) as i32,
                Color::Rgb(255, 205, 230),
            );
        }
    }

    for i in 0..7 {
        let fi = i as f64;
        let period = 5.0 + hash(fi + 80.0) * 5.0;
        let progress = (t / period + hash(fi + 90.0)).fract();

        let start_x = hash(fi + 100.0) * w as f64 * 0.8;
        let start_y = hash(fi + 110.0) * h as f64 * 0.55;
        let x = start_x + progress * size * 0.9;
        let y = start_y + progress * size * 0.48;

        let tail = 8.0 + treble * 12.0;
        for j in 0..9 {
            let k = j as f64 / 9.0;
            let tx = x - tail * k;
            let ty = y - tail * 0.48 * k;
            let color = if j < 3 {
                Color::Rgb(255, 210, 235)
            } else {
                Color::Rgb(205, 85, 175)
            };
            plot(canvas, w, h, tx as i32, ty as i32, color);
        }

        if i % 2 == 0 {
            plot(canvas, w, h, x as i32, y as i32, Color::Rgb(255, 245, 255));
        }
    }

    for i in 0..95 {
        let fi = i as f64;
        let angle = hash(fi * 4.13 + 200.0) * std::f64::consts::TAU;
        let seed = hash(fi * 7.71 + 300.0);
        let speed = 0.35 + seed * 1.1;
        let phase = (t * speed * 0.22 + seed).fract();

        let radius = size * (0.30 + phase * (0.85 + bass * 0.65));
        let x = cx + angle.cos() * radius;
        let y = cy + angle.sin() * radius * 0.82;

        let flicker = (t * (5.0 + treble * 12.0) + fi).sin().abs();
        let color = if flicker > 0.78 {
            Color::Rgb(255, 225, 250)
        } else if i % 3 == 0 {
            Color::Rgb(255, 105, 185)
        } else {
            Color::Rgb(175, 65, 185)
        };

        plot(canvas, w, h, x as i32, y as i32, color);

        if flicker > 0.92 && treble > 0.15 {
            draw_line(
                canvas, w, h,
                x as i32 - 1, y as i32,
                x as i32 + 1, y as i32,
                Color::Rgb(255, 190, 235),
            );
        }
    }

    let infinity_scale = size * (0.82 + mid * 0.08);
    let mut infinity_previous: Option<(i32, i32)> = None;

    for i in 0..=260 {
        let a = i as f64 / 260.0 * std::f64::consts::TAU;
        let q = a + t * 0.22;
        let denom = 1.0 + q.cos() * q.cos();

        let ix = cx + (infinity_scale * q.sin() / denom);
        let iy = cy + (infinity_scale * q.sin() * q.cos() / denom) * 0.42;

        let point = (ix as i32, iy as i32);
        if let Some((ox, oy)) = infinity_previous {
            if i % 2 == 0 {
                let color = if i % 8 < 4 {
                    Color::Rgb(205, 95, 225)
                } else {
                    Color::Rgb(255, 115, 190)
                };
                draw_line(canvas, w, h, ox, oy, point.0, point.1, color);
            }
        }
        infinity_previous = Some(point);
    }

    let q = t * 0.75;
    let denom = 1.0 + q.cos() * q.cos();
    let ix = cx + infinity_scale * q.sin() / denom;
    let iy = cy + infinity_scale * q.sin() * q.cos() / denom * 0.42;
    plot(canvas, w, h, ix as i32, iy as i32, Color::Rgb(255, 235, 255));

    let core_flash = (heartbeat * 0.75 + bass * 0.25).clamp(0.0, 1.0);
    let flash_radius = 2 + (core_flash * 5.0) as i32;

    for dy in -flash_radius..=flash_radius {
        for dx in -flash_radius..=flash_radius {
            let d2 = dx * dx + dy * dy;
            if d2 <= flash_radius * flash_radius {
                let color = if d2 < flash_radius * flash_radius / 3 {
                    Color::Rgb(255, 235, 250)
                } else {
                    Color::Rgb(255, 105, 175)
                };
                plot(canvas, w, h, cx as i32 + dx, cy as i32 + dy, color);
            }
        }
    }

    draw_floating_text(
        canvas,
        w,
        h,
        t,
        &["LIZA", "MY LOVE", "FOREVER", "MY UNIVERSE", "MY LIFE", "♥"],
    );
}
