mod core;
mod objects;
mod materials;
mod camera;

use crate::core::color;
use crate::core::{ray::Ray, vec3::Point3, color::Color, common};
use crate::objects::{sphere::Sphere, cube::Cube, cylinder::Cylinder, hittable::Hittable, hittable_list::HittableList};
use crate::materials::material::{Lambertian, Metal};
use crate::camera::camera::Camera;
use crate::objects::hittable::HitRecord;

use core::vec3;
use std::rc::Rc;
use std::io::Write;


fn ray_color(r: &Ray, world: &HittableList, depth: i32, light_pos: Point3, light_intensity: f64) -> Color {
    if depth <= 0 {
        return Color::new(0.0, 0.0, 0.0); // Noir pour les rayons terminés
    }

    let mut rec = HitRecord::new();
    if world.hit(r, 0.001, common::INFINITY, &mut rec) {
        let mut attenuation = Color::default();
        let mut scattered = Ray::default();

        if rec
            .mat
            .as_ref()
            .unwrap()
            .scatter(r, &rec, &mut attenuation, &mut scattered)
        {
            if is_in_shadow(rec.p, world, light_pos) {
                return Color::new(0.2, 0.2, 0.2); // Ombre noire ou sombre
            }
            // Appliquer la luminosité
            return attenuation * ray_color(&scattered, world, depth - 1, light_pos, light_intensity) * light_intensity;
        }

        return Color::new(0.0, 0.0, 0.0);
    }

    // Couleur d'arrière-plan (ciel bleu)
    let unit_direction = vec3::unit_vector(r.direction());
    let t = 0.5 * (unit_direction.y() + 1.0);
    (1.0 - t) * Color::new(1.0, 1.0, 1.0) + t * Color::new(0.5, 0.7, 1.0)
}


fn render_scene(
    world: &HittableList,
    cam: &Camera,
    width: i32,
    height: i32,
    light_pos: Point3,
    light_intensity_percent: u32,
    filename: &str,
) {
    const SAMPLES_PER_PIXEL: i32 = 100;
    const MAX_DEPTH: i32 = 50;

    // Convertir le pourcentage en une intensité utilisable
    let light_intensity = percent_to_intensity(light_intensity_percent);

    let mut file = std::fs::File::create(filename).expect("Unable to create file");
    writeln!(file, "P3\n{} {}\n255", width, height).expect("Unable to write to file");

    let bar_width = 50; // Largeur de la barre

    for j in (0..height).rev() {
        // Calculer le pourcentage de progression
        let progress = ((height - j) as f64 / height as f64) * 100.0;
        let filled = (progress / 100.0 * bar_width as f64) as usize;

        // Afficher la barre ASCII
        print!("\rRendering: [{}>{:<width$}] {:.1}%", "=".repeat(filled), "", progress, width = bar_width - filled);
        std::io::stdout().flush().unwrap();
        
        for i in 0..width {
            let mut pixel_color = Color::new(0.0, 0.0, 0.0);
            for _ in 0..SAMPLES_PER_PIXEL {
                let u = (i as f64 + common::random_double()) / (width - 1) as f64;
                let v = (j as f64 + common::random_double()) / (height - 1) as f64;
                let r = cam.get_ray(u, v);
                pixel_color += ray_color(&r, world, MAX_DEPTH, light_pos, light_intensity);
            }
            color::write_color(&mut file, pixel_color, SAMPLES_PER_PIXEL);
        }
    }
    eprint!("\nDone: {}\n", filename);
}

fn percent_to_intensity(percent: u32) -> f64 {
    (percent as f64) / 100.0
}



fn scene1() -> HittableList {
    let mut world = HittableList::new();
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5))); // Luminosité inférieure
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));
    let sphere_material = Rc::new(Lambertian::new(Color::new(0.8,0.3,0.3)));
    let sphere = Sphere::new(Point3::new(0.0, 1.5, 0.0), 1.0, sphere_material);
    world.add(Box::new(sphere));

    world
}

fn scene2() -> HittableList {
    let mut world = HittableList::new();
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5))); // Luminosité inférieure
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    let cube_material = Rc::new(Lambertian::new(Color::new(0.8, 0.3, 0.3)));
    let cube = Cube::new(
        Point3::new(-1.0, 1.0, 0.0),
        Point3::new(1.0, 3.0, 2.0),
        cube_material,
    );
    world.add(Box::new(cube));

    world
}

fn scene3() -> HittableList {
    let mut world = HittableList::new();

    // Sol
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    // Sphère (placée à gauche)
    let sphere_material = Rc::new(Lambertian::new(Color::new(0.8, 0.1, 0.2)));
    let sphere = Sphere::new(Point3::new(-4.0, 1.5, 2.0), 1.0, sphere_material);
    world.add(Box::new(sphere));

    // Cube (placé au centre)
    let cube_material = Rc::new(Lambertian::new(Color::new(0.2, 0.2, 0.3)));
    let cube = Cube::new(
        Point3::new(3.0, 0.0, -1.0), // Coordonnées minimales
        Point3::new(5.0, 2.0, 1.0),  // Coordonnées maximales
        cube_material,
    );
    world.add(Box::new(cube));

    // Cylindre (placé à droite)
    let cylinder_material = Rc::new(Metal::new(Color::new(0.9, 0.1, 0.1), 0.0));
    let cylinder = Cylinder::new(Point3::new(0.0, 0.0, 0.0), 1.5, 0.5, cylinder_material);
    world.add(Box::new(cylinder));

    world
}

fn is_in_shadow(p: Point3, world: &HittableList, light_pos: Point3) -> bool {
    let direction_to_light = light_pos - p;
    let light_distance = direction_to_light.length();
    let shadow_ray = Ray::new(p, vec3::unit_vector(direction_to_light));

    let mut temp_rec = HitRecord::new();
    if world.hit(&shadow_ray, 0.001, light_distance, &mut temp_rec) {
        return true; // Un objet bloque la lumière
    }
    false
}

fn main() {
    const ASPECT_RATIO: f64 = 3.0 / 2.0;
    const IMAGE_WIDTH: i32 = 800;
    const IMAGE_HEIGHT: i32 = (IMAGE_WIDTH as f64 / ASPECT_RATIO) as i32;

    // Scene 1: Sphere only
    let light_pos_scene1 = Point3::new(-5.0, 5.0, -5.0); // Position de la lumière pour scène 1
    let camera1 = Camera::new(
        Point3::new(-2.0, 3.0, -5.5), // Position
        Point3::new(0.0, 0.0, 0.0),    // Point regardé
        Point3::new(0.0, 1.0, 0.0),    // Orientation verticale
        90.0,                          // Champ de vision
        ASPECT_RATIO,                  // Ratio d'aspect
        0.1,                           // Aperture
        10.0,                          // Distance focale
    );
    
    render_scene(&scene1(), &camera1, IMAGE_WIDTH, IMAGE_HEIGHT, light_pos_scene1, 100,"sphere_scene.ppm");

    // // Scene 2: Plane and Cube
    let light_pos_scene2 = Point3::new(-5.0, 5.0, -5.0); // Position de la lumière pour scène 2
    let camera2 = Camera::new(
        Point3::new(0.0, 4.0, -5.5),
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        90.0,
        ASPECT_RATIO,
        0.1,
        10.0,
    );
    render_scene(&scene2(), &camera2, IMAGE_WIDTH, IMAGE_HEIGHT, light_pos_scene2, 90,"plane_cube_scene.ppm");

    // Scene 3: All objects (sphere, cube, cylinder, plane)
    let light_pos_scene3 = Point3::new(-5.0, 5.0, -5.0); // Position de la lumière pour scène 3
    let camera3 = Camera::new(
        Point3::new(-2.5, 4.0, -5.5),
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        90.0,
        ASPECT_RATIO,
        0.1,
        10.0,
    );
    render_scene(&scene3(), &camera3, IMAGE_WIDTH, IMAGE_HEIGHT, light_pos_scene3, 100,"all_objects_scene.ppm");

    // Scene 4: Same as scene 3 but with different camera position
    let camera4 = Camera::new(
        Point3::new(-10.0, 5.0, -10.0),
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        90.0,
        ASPECT_RATIO,
        0.1,
        10.0,
    );
    render_scene(&scene3(), &camera4, IMAGE_WIDTH, IMAGE_HEIGHT, light_pos_scene3, 100,"all_objects_different_perspective.ppm");
}

