use crate::ray::Ray;
use super::Object;

pub struct Sphere {
    pub center: (f64, f64, f64), // Centre de la sphère
    pub radius: f64,            // Rayon de la sphère
    pub color: (u8, u8, u8),    // Couleur de la sphère
}

impl Sphere {
    /// Crée une nouvelle sphère
    pub fn new(center: (f64, f64, f64), radius: f64, color: (u8, u8, u8)) -> Self {
        Sphere {
            center,
            radius,
            color,
        }
    }
}

impl Object for Sphere {
    /// Vérifie si un rayon intersecte la sphère et retourne la distance
    fn intersect(&self, ray: &Ray) -> Option<f64> {
        let (cx, cy, cz) = self.center;
        let (ox, oy, oz) = ray.origin;
        let (dx, dy, dz) = ray.direction;

        // Vecteur entre l'origine du rayon et le centre de la sphère
        let oc = (ox - cx, oy - cy, oz - cz);

        // Coefficients de l'équation quadratique
        let a = dx * dx + dy * dy + dz * dz;
        let b = 2.0 * (oc.0 * dx + oc.1 * dy + oc.2 * dz);
        let c = oc.0 * oc.0 + oc.1 * oc.1 + oc.2 * oc.2 - self.radius * self.radius;

        // Discriminant
        let discriminant = b * b - 4.0 * a * c;

        if discriminant < 0.0 {
            return None; // Pas d'intersection
        }

        // Calcul des racines de l'équation quadratique
        let t0 = (-b - discriminant.sqrt()) / (2.0 * a);
        let t1 = (-b + discriminant.sqrt()) / (2.0 * a);

        // Retourne la distance de la première intersection visible
        if t0 >= 0.0 {
            Some(t0)
        } else if t1 >= 0.0 {
            Some(t1)
        } else {
            None
        }
    }

    /// Retourne la couleur de la sphère
    fn color(&self) -> (u8, u8, u8) {
        self.color
    }
}
