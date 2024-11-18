use crate::ray::Ray;

pub struct Camera {
    pub position: (f64, f64, f64), // Position de la caméra
    pub look_at: (f64, f64, f64),  // Point que la caméra regarde
    pub up: (f64, f64, f64),       // Vecteur "haut" de la caméra
    pub fov: f64,                  // Champ de vision (en degrés)
    pub aspect_ratio: f64,         // Ratio largeur/hauteur
}

impl Camera {
    /// Crée une nouvelle caméra
    pub fn new(
        position: (f64, f64, f64),
        look_at: (f64, f64, f64),
        up: (f64, f64, f64),
        fov: f64,
        aspect_ratio: f64,
    ) -> Self {
        Camera {
            position,
            look_at,
            up,
            fov,
            aspect_ratio,
        }
    }

    /// Génère un rayon pour un pixel donné
    pub fn generate_ray(&self, x: usize, y: usize, width: usize, height: usize) -> Ray {
        // Calcul des dimensions de l'écran en unités de monde
        let theta = (self.fov * std::f64::consts::PI / 180.0).tan();
        let viewport_height = 2.0 * theta;
        let viewport_width = viewport_height * self.aspect_ratio;

        // Calcul du système de coordonnées de la caméra
        let forward = normalize((
            self.look_at.0 - self.position.0,
            self.look_at.1 - self.position.1,
            self.look_at.2 - self.position.2,
        ));
        let right = cross(forward, self.up);
        let up = cross(right, forward);

        // Calcul de l'origine du viewport
        let horizontal = scale(right, viewport_width);
        let vertical = scale(up, viewport_height);
        let lower_left_corner = (
            self.position.0 - horizontal.0 / 2.0 - vertical.0 / 2.0 + forward.0,
            self.position.1 - horizontal.1 / 2.0 - vertical.1 / 2.0 + forward.1,
            self.position.2 - horizontal.2 / 2.0 - vertical.2 / 2.0 + forward.2,
        );

        // Calcul de la direction du rayon pour le pixel donné
        let u = x as f64 / (width - 1) as f64;
        let v = y as f64 / (height - 1) as f64;
        let pixel_position = (
            lower_left_corner.0 + u * horizontal.0 + v * vertical.0,
            lower_left_corner.1 + u * horizontal.1 + v * vertical.1,
            lower_left_corner.2 + u * horizontal.2 + v * vertical.2,
        );

        let direction = normalize((
            pixel_position.0 - self.position.0,
            pixel_position.1 - self.position.1,
            pixel_position.2 - self.position.2,
        ));

        Ray::new(self.position, direction)
    }
}

/// Normalise un vecteur
fn normalize(vector: (f64, f64, f64)) -> (f64, f64, f64) {
    let magnitude = (vector.0 * vector.0 + vector.1 * vector.1 + vector.2 * vector.2).sqrt();
    (vector.0 / magnitude, vector.1 / magnitude, vector.2 / magnitude)
}

/// Produit vectoriel
fn cross(v1: (f64, f64, f64), v2: (f64, f64, f64)) -> (f64, f64, f64) {
    (
        v1.1 * v2.2 - v1.2 * v2.1,
        v1.2 * v2.0 - v1.0 * v2.2,
        v1.0 * v2.1 - v1.1 * v2.0,
    )
}

/// Multiplie un vecteur par un scalaire
fn scale(vector: (f64, f64, f64), scalar: f64) -> (f64, f64, f64) {
    (vector.0 * scalar, vector.1 * scalar, vector.2 * scalar)
}
