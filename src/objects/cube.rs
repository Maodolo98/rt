use std::rc::Rc;

use crate::core::vec3::{Point3, Vec3};
use crate::core::ray::Ray;
use crate::objects::hittable::{Hittable, HitRecord};
use crate::materials::material::Material;

/// Représente un cube aligné avec les axes.
pub struct Cube {

    min: Point3,

    max: Point3,
    
    mat: Rc<dyn Material>,
}

impl Cube {
    /// Crée un nouveau cube.
    ///
    /// # Paramètres
    /// - `min`: Coordonnées du coin inférieur gauche (le plus petit).
    /// - `max`: Coordonnées du coin supérieur droit (le plus grand).
    /// - `mat`: Matériau associé au cube.
    pub fn new(min: Point3, max: Point3, mat: Rc<dyn Material>) -> Self {
        Cube { min, max, mat }
    }
}

impl Hittable for Cube {
    /// Vérifie si un rayon intersecte le cube.
    ///
    /// # Paramètres
    /// - `ray`: Rayon incident.
    /// - `t_min`: Distance minimale pour une intersection valide.
    /// - `t_max`: Distance maximale pour une intersection valide.
    /// - `rec`: Informations sur l'intersection.
    ///
    /// # Retour
    /// - `true` si le rayon intersecte le cube, sinon `false`.
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let mut t_min = t_min;
        let mut t_max = t_max;

        // Vérifier les intersections sur chaque axe
        for axis in 0..3 {
            let inv_d = match axis {
                0 => 1.0 / ray.direction().x(),
                1 => 1.0 / ray.direction().y(),
                2 => 1.0 / ray.direction().z(),
                _ => unreachable!(),
            };

            let (ray_origin, min, max) = match axis {
                0 => (ray.origin().x(), self.min.x(), self.max.x()),
                1 => (ray.origin().y(), self.min.y(), self.max.y()),
                2 => (ray.origin().z(), self.min.z(), self.max.z()),
                _ => unreachable!(),
            };

            let t0 = (min - ray_origin) * inv_d;
            let t1 = (max - ray_origin) * inv_d;

            let (t0, t1) = if inv_d < 0.0 { (t1, t0) } else { (t0, t1) };

            t_min = t_min.max(t0);
            t_max = t_max.min(t1);

            if t_max <= t_min {
                return false;
            }
        }

        rec.t = t_min;
        rec.p = ray.at(t_min);
        rec.mat = Some(self.mat.clone());

        // Déterminer la normale de la face touchée
        let outward_normal = if (rec.p.x() - self.min.x()).abs() < 1e-8 {
            Vec3::new(-1.0, 0.0, 0.0)
        } else if (rec.p.x() - self.max.x()).abs() < 1e-8 {
            Vec3::new(1.0, 0.0, 0.0)
        } else if (rec.p.y() - self.min.y()).abs() < 1e-8 {
            Vec3::new(0.0, -1.0, 0.0)
        } else if (rec.p.y() - self.max.y()).abs() < 1e-8 {
            Vec3::new(0.0, 1.0, 0.0)
        } else if (rec.p.z() - self.min.z()).abs() < 1e-8 {
            Vec3::new(0.0, 0.0, -1.0)
        } else {
            Vec3::new(0.0, 0.0, 1.0)
        };

        rec.set_face_normal(ray, outward_normal);

        true
    }
}
