use crate::hittable::{HitRecord, Hittable};
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};
use crate::material::Material;
use std::rc::Rc;

pub struct Cube {
    min: Point3,
    max: Point3,
    mat: Rc<dyn Material>,
}

impl Cube {
    pub fn new(min: Point3, max: Point3, mat: Rc<dyn Material>) -> Cube {
        Cube { min, max, mat }
    }
}

impl Hittable for Cube {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let mut t_min = t_min;
        let mut t_max = t_max;

        for a in 0..3 {
            let inv_d = 1.0 / r.direction()[a];
            let t0 = (self.min[a] - r.origin()[a]) * inv_d;
            let t1 = (self.max[a] - r.origin()[a]) * inv_d;

            let (t0, t1) = if inv_d < 0.0 { (t1, t0) } else { (t0, t1) };

            t_min = t_min.max(t0);
            t_max = t_max.min(t1);

            if t_max <= t_min {
                return false;
            }
        }

        rec.t = t_min;
        rec.p = r.at(rec.t);
        let outward_normal = self.calculate_normal(&rec.p);
        rec.set_face_normal(r, outward_normal);
        rec.mat = Some(self.mat.clone());

        true
    }
}

impl Cube {
    fn calculate_normal(&self, p: &Point3) -> Vec3 {
        let epsilon = 1e-4;
        if (p.x() - self.min.x()).abs() < epsilon {
            Vec3::new(-1.0, 0.0, 0.0)
        } else if (p.x() - self.max.x()).abs() < epsilon {
            Vec3::new(1.0, 0.0, 0.0)
        } else if (p.y() - self.min.y()).abs() < epsilon {
            Vec3::new(0.0, -1.0, 0.0)
        } else if (p.y() - self.max.y()).abs() < epsilon {
            Vec3::new(0.0, 1.0, 0.0)
        } else if (p.z() - self.min.z()).abs() < epsilon {
            Vec3::new(0.0, 0.0, -1.0)
        } else {
            Vec3::new(0.0, 0.0, 1.0)
        }
    }
}
