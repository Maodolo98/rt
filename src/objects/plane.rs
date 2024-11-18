// Objet plan
use crate::ray::Ray;
use super::Object;

pub struct Plane {
    pub point: (f64, f64, f64),  // Un point sur le plan
    pub normal: (f64, f64, f64), // La normale du plan
    pub color: (u8, u8, u8),     // La couleur du plan
}

impl Plane {
    /// Crée un nouveau plan
    pub fn new(point: (f64, f64, f64), normal: (f64, f64, f64), color: (u8, u8, u8)) -> Self {
        // Normaliser la normale pour assurer la cohérence
        let normal = normalize(normal);
        Plane { point, normal, color }
    }
}

impl Object for Plane {
    /// Vérifie si un rayon intersecte le plan et retourne la distance
    fn intersect(&self, ray: &Ray) -> Option<f64> {
        let (px, py, pz) = self.point;
        let (nx, ny, nz) = self.normal;
        let (ox, oy, oz) = ray.origin;
        let (dx, dy, dz) = ray.direction;

        // Calcul du dénominateur : direction du rayon dot normale du plan
        let denom = nx * dx + ny * dy + nz * dz;

        if denom.abs() < 1e-6 {
            return None; // Le rayon est parallèle au plan
        }

        // Calcul de la distance t
        let t = ((px - ox) * nx + (py - oy) * ny + (pz - oz) * nz) / denom;

        if t >= 0.0 {
            Some(t)
        } else {
            None // Intersection derrière la caméra
        }
    }

    /// Retourne la couleur du plan
    fn color(&self) -> (u8, u8, u8) {
        self.color
    }
}

/// Fonction utilitaire pour normaliser un vecteur
fn normalize(vector: (f64, f64, f64)) -> (f64, f64, f64) {
    let magnitude = (vector.0 * vector.0 + vector.1 * vector.1 + vector.2 * vector.2).sqrt();
    (vector.0 / magnitude, vector.1 / magnitude, vector.2 / magnitude)
}
