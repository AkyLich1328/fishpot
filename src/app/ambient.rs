use super::App;

impl App {
    pub fn update_ambient(&mut self) {
        let (bass, mid, treble, energy) = {
            let data = self.audio_data.lock().unwrap();
            if data.len() == 32 {
                let b = data[0..8].iter().map(|&x| x as f64 / 255.0).sum::<f64>() / 8.0;
                let m = data[8..20].iter().map(|&x| x as f64 / 255.0).sum::<f64>() / 12.0;
                let t = data[20..32].iter().map(|&x| x as f64 / 255.0).sum::<f64>() / 12.0;
                let e = data.iter().map(|&x| x as f64 / 255.0).sum::<f64>() / 32.0;
                (b, m, t, e)
            } else {
                let t = self.viz_time;
                ((t * 5.0).sin() * 0.3 + 0.4, 0.5, (t * 3.0).cos() * 0.3 + 0.4, 0.5)
            }
        };

        let is_heavy = bass > 0.5 || (bass > 0.35 && treble > 0.45);
        let is_light = energy < 0.45 && bass < 0.4;
        let spawn_mult = if is_heavy { 1.5 } else if is_light { 0.5 } else { 1.5 };
        let spawn = ((1.0 + bass * 8.0 + energy * 4.0) * spawn_mult) as usize;
        
        for _ in 0..spawn { self.ambient_particles.push(super::state::Particle::spawn(bass, mid, treble)); }

        for p in &mut self.ambient_particles {
            p.x += p.vx; p.y += p.vy; p.phase += 0.02;
            p.vy += (p.phase).sin() * 0.0001;
            p.life -= p.decay;
            p.hue = (p.hue + 0.0003) % 1.0;
        }

        self.ambient_particles.retain(|p| p.life > 0.0 && p.x > -0.1);
        let cap = self.config.theme.ambient_count.max(50);
        if self.ambient_particles.len() > cap {
            self.ambient_particles.drain(0..self.ambient_particles.len() - cap);
        }
    }
}