use std::rc::Rc;

use crate::core::ray::Ray;
use crate::core::vec3::{unit_vector, Point3, Vec3};
use crate::materials::material::Material;
use crate::objects::hittable::{HitRecord, Hittable};

pub struct Cylinder {
    base: Point3,
    height: f64,
    radius: f64,
    mat: Rc<dyn Material>,
    //sedia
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
        let mut _temp_rec = HitRecord::new();
        let mut hit_anything = false;
        let mut closest_so_far = t_max;

        // Check for intersection with the curved surface of the cylinder
        let oc = r.origin() - self.base;

        let a = r.direction().x() * r.direction().x() + r.direction().z() * r.direction().z();
        let b = 2.0 * (oc.x() * r.direction().x() + oc.z() * r.direction().z());
        let c = oc.x() * oc.x() + oc.z() * oc.z() - self.radius * self.radius;

        let discriminant = b * b - 4.0 * a * c;

        if discriminant >= 0.0 {
            let sqrt_d = discriminant.sqrt();
            let mut root = (-b - sqrt_d) / (2.0 * a);

            if root < t_min || root > t_max {
                root = (-b + sqrt_d) / (2.0 * a);
            }

            if root >= t_min && root <= t_max {
                let y = oc.y() + root * r.direction().y();
                if y >= 0.0 && y <= self.height {
                    hit_anything = true;
                    closest_so_far = root;

                    rec.t = root;
                    rec.p = r.at(rec.t);
                    let outward_normal = unit_vector(Vec3::new(
                        rec.p.x() - self.base.x(),
                        0.0,
                        rec.p.z() - self.base.z(),
                    ));
                    rec.set_face_normal(r, outward_normal);
                    rec.mat = Some(self.mat.clone());
                }
            }
        }

        // Check for intersection with the bottom cap
        let t_cap_bottom = (self.base.y() - r.origin().y()) / r.direction().y();
        if t_cap_bottom >= t_min && t_cap_bottom <= closest_so_far {
            let p = r.at(t_cap_bottom);
            if (p.x() - self.base.x()).powi(2) + (p.z() - self.base.z()).powi(2)
                <= self.radius.powi(2)
            {
                hit_anything = true;
                closest_so_far = t_cap_bottom;

                rec.t = t_cap_bottom;
                rec.p = p;
                rec.set_face_normal(r, Vec3::new(0.0, -1.0, 0.0));
                rec.mat = Some(self.mat.clone());
            }
        }

        // Check for intersection with the top cap
        let t_cap_top = ((self.base.y() + self.height) - r.origin().y()) / r.direction().y();
        if t_cap_top >= t_min && t_cap_top <= closest_so_far {
            let p = r.at(t_cap_top);
            if (p.x() - self.base.x()).powi(2) + (p.z() - self.base.z()).powi(2)
                <= self.radius.powi(2)
            {
                hit_anything = true;
                // closest_so_far = t_cap_top;

                rec.t = t_cap_top;
                rec.p = p;
                rec.set_face_normal(r, Vec3::new(0.0, 1.0, 0.0));
                rec.mat = Some(self.mat.clone());
            }
        }

        hit_anything
    }
}
