use crate::ray::Ray;
use super::Object;

pub struct Cylinder {
    pub base_center: (f64, f64, f64), // Centre de la base du cylindre
    pub radius: f64,                 // Rayon du cylindre
    pub height: f64,                 // Hauteur du cylindre
    pub color: (u8, u8, u8),         // Couleur du cylindre
}

impl Cylinder {
    /// Crée un nouveau cylindre
    pub fn new(base_center: (f64, f64, f64), radius: f64, height: f64, color: (u8, u8, u8)) -> Self {
        Cylinder {
            base_center,
            radius,
            height,
            color,
        }
    }
}

impl Object for Cylinder {
    /// Vérifie si un rayon intersecte le cylindre et retourne la distance
    fn intersect(&self, ray: &Ray) -> Option<f64> {
        // Rayon du cylindre aligné sur l'axe y
        let (cx, cy, cz) = self.base_center;
        let dx = ray.direction.0;
        let dz = ray.direction.2;
        let ox = ray.origin.0 - cx;
        let oy = ray.origin.1 - cy;
        let oz = ray.origin.2 - cz;

        // Calculer les coefficients de l'équation quadratique pour la surface latérale
        let a = dx * dx + dz * dz;
        let b = 2.0 * (ox * dx + oz * dz);
        let c = ox * ox + oz * oz - self.radius * self.radius;

        // Résoudre l'équation quadratique
        let discriminant = b * b - 4.0 * a * c;
        if discriminant < 0.0 {
            return None; // Pas d'intersection
        }

        let t0 = (-b - discriminant.sqrt()) / (2.0 * a);
        let t1 = (-b + discriminant.sqrt()) / (2.0 * a);

        // Vérifier les limites en hauteur (base et sommet)
        let y0 = oy + t0 * ray.direction.1;
        let y1 = oy + t1 * ray.direction.1;

        let mut t_closest = None;

        if y0 >= 0.0 && y0 <= self.height && t0 >= 0.0 {
            t_closest = Some(t0);
        }

        if y1 >= 0.0 && y1 <= self.height && t1 >= 0.0 {
            if let Some(t) = t_closest {
                if t1 < t {
                    t_closest = Some(t1);
                }
            } else {
                t_closest = Some(t1);
            }
        }

        t_closest
    }

    /// Retourne la couleur du cylindre
    fn color(&self) -> (u8, u8, u8) {
        self.color
    }
}
