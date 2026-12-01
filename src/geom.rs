use std::f32::consts::TAU;

/// Spread `n` points evenly (by arc length) along a polyline.
pub fn along(points: &[(f32, f32)], n: usize) -> Vec<(f32, f32)> {
    let seg: Vec<f32> = points
        .windows(2)
        .map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt())
        .collect();
    let total: f32 = seg.iter().sum();
    (0..n)
        .map(|k| {
            let mut d = total * (k as f32 + 0.5) / n as f32;
            for (i, &len) in seg.iter().enumerate() {
                if d <= len || i == seg.len() - 1 {
                    let f = (d / len).min(1.0);
                    let (a, b) = (points[i], points[i + 1]);
                    return (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                }
                d -= len;
            }
            unreachable!()
        })
        .collect()
}

/// House coordinates: walls span x 0..10, y 0..5, the roof peaks at (5, 8.2).
pub const ROOF_PATH: [(f32, f32); 3] = [(-0.4, 5.0), (5.0, 8.2), (10.4, 5.0)];
pub const EAVE_PATH: [(f32, f32); 2] = [(-0.4, 4.6), (10.4, 4.6)];

/// A garland that winds up a cone-shaped tree, narrowing as it climbs.
pub fn spiral(cx: f32, y0: f32, height: f32, half_w: f32, n: usize, turns: f32) -> Vec<(f32, f32)> {
    (0..n)
        .map(|i| {
            let t = (i as f32 + 0.5) / n as f32;
            let y = y0 + 0.9 + t * (height - 1.9);
            let half = (1.0 - t) * half_w * 0.88;
            (cx + half * (t * turns * TAU).sin(), y)
        })
        .collect()
}