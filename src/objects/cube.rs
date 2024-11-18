use crate::ray::Ray;
use super::Object;

pub struct Cube {
    pub min: (f64, f64, f64), // Coordonnées du coin minimum (x_min, y_min, z_min)
    pub max: (f64, f64, f64), // Coordonnées du coin maximum (x_max, y_max, z_max)
    pub color: (u8, u8, u8),  // Couleur du cube
}

impl Cube {
    /// Crée un nouveau cube avec un coin minimum et un coin maximum
    pub fn new(min: (f64, f64, f64), max: (f64, f64, f64), color: (u8, u8, u8)) -> Self {
        Cube { min, max, color }
    }
}

impl Object for Cube {
    /// Vérifie si un rayon intersecte le cube et retourne la distance si c'est le cas
    fn intersect(&self, ray: &Ray) -> Option<f64> {
        // Initialiser les temps d'entrée et de sortie pour chaque axe
        let (mut t_min, mut t_max) = (f64::NEG_INFINITY, f64::INFINITY);

        for i in 0..3 {
            let origin = [ray.origin.0, ray.origin.1, ray.origin.2][i];
            let direction = [ray.direction.0, ray.direction.1, ray.direction.2][i];
            let (min, max) = ([self.min.0, self.min.1, self.min.2][i], [self.max.0, self.max.1, self.max.2][i]);

            if direction != 0.0 {
                // Calculer t0 (entrée) et t1 (sortie) pour ce plan
                let t0 = (min - origin) / direction;
                let t1 = (max - origin) / direction;

                // Assurez-vous que t0 est avant t1
                let (t0, t1) = if t0 < t1 { (t0, t1) } else { (t1, t0) };

                // Mettre à jour t_min et t_max pour inclure cet axe
                t_min = t_min.max(t0);
                t_max = t_max.min(t1);

                // Si le rayon sort avant d'entrer, il n'y a pas d'intersection
                if t_min > t_max {
                    return None;
                }
            } else if origin < min || origin > max {
                // Si le rayon est parallèle à cet axe mais en dehors des limites
                return None;
            }
        }

        // Si t_min est positif, l'intersection est devant le rayon
        if t_min >= 0.0 {
            Some(t_min)
        } else {
            None
        }
    }

    /// Retourne la couleur du cube
    fn color(&self) -> (u8, u8, u8) {
        self.color
    }
}
