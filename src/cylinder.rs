use crate::hittable::{HitRecord, Hittable};
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3, unit_vector};
use crate::material::Material;
use std::rc::Rc;

pub struct Cylinder {
    base: Point3,
    height: f64,
    radius: f64,
    mat: Rc<dyn Material>,
}

impl Cylinder {
    pub fn new(base: Point3, height: f64, radius: f64, mat: Rc<dyn Material>) -> Self {
        Self {
            base,
            height,
            radius,
            mat,
        }
    }
}

impl Hittable for Cylinder {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let oc = r.origin() - self.base;

        let a = r.direction().x() * r.direction().x() + r.direction().z() * r.direction().z();
        let b = 2.0 * (oc.x() * r.direction().x() + oc.z() * r.direction().z());
        let c = oc.x() * oc.x() + oc.z() * oc.z() - self.radius * self.radius;

        let discriminant = b * b - 4.0 * a * c;

        if discriminant < 0.0 {
            return false;
        }

        let sqrt_d = discriminant.sqrt();
        let mut root = (-b - sqrt_d) / (2.0 * a);

        if root < t_min || t_max < root {
            root = (-b + sqrt_d) / (2.0 * a);
            if root < t_min || t_max < root {
                return false;
            }
        }

        let y = oc.y() + root * r.direction().y();
        if y < 0.0 || y > self.height {
            return false;
        }

        rec.t = root;
        rec.p = r.at(rec.t);
        let outward_normal = unit_vector(Vec3::new(
            rec.p.x() - self.base.x(),
            0.0,
            rec.p.z() - self.base.z(),
        ));
        rec.set_face_normal(r, outward_normal);
        rec.mat = Some(self.mat.clone());
        true
    }
}
