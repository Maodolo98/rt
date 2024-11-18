// Gestion des rayons

pub struct Ray {
    pub origin: (f64, f64, f64),
    pub direction: (f64, f64, f64),
}

impl Ray {
    pub fn new(origin: (f64, f64, f64), direction: (f64, f64, f64)) -> Self {
        Ray { origin, direction }
    }
}
