mod camera;
mod color;
mod common;
mod hittable;
mod hittable_list;
mod material;
mod ray;
mod sphere;
mod cube;
mod cylinder;
mod vec3;

use std::fs::File;
use std::io::{BufWriter, Write};
use std::rc::Rc;

use camera::Camera;
use color::Color;
use hittable::Hittable;
use hittable_list::HittableList;
use material::Lambertian;
use ray::Ray;
use sphere::Sphere;
use cube::Cube;
use cylinder::Cylinder;
use vec3::{Point3, Vec3};

/// Calcule la couleur retournée par un rayon
fn ray_color(r: &Ray, world: &dyn Hittable, depth: i32) -> Color {
    if depth <= 0 {
        return Color::new(0.0, 0.0, 0.0); // Noir : pas de lumière réfléchie.
    }

    let mut rec = hittable::HitRecord::new();
    if world.hit(r, 0.001, common::INFINITY, &mut rec) {
        let mut scattered = Ray::default();
        let mut attenuation = Color::default();
        if rec
            .mat
            .as_ref()
            .unwrap()
            .scatter(r, &rec, &mut attenuation, &mut scattered)
        {
            return attenuation * ray_color(&scattered, world, depth - 1);
        }
        return Color::new(0.0, 0.0, 0.0); // Si aucune diffusion, noir.
    }

    // Dégradé bleu clair/blanc pour l'arrière-plan
    let unit_direction = vec3::unit_vector(r.direction());
    let t = 0.5 * (unit_direction.y() + 1.0);
    (1.0 - t) * Color::new(1.0, 1.0, 1.0) + t * Color::new(0.5, 0.7, 1.0)
}

/// Rend une scène et écrit l'image dans un fichier PPM
fn render_scene(
    filename: &str,
    world: &HittableList,
    cam: &Camera,
    image_width: i32,
    image_height: i32,
    samples_per_pixel: i32,
    max_depth: i32,
) {
    let file = File::create(filename).expect("Unable to create file");
    let mut writer = BufWriter::new(file);

    writeln!(writer, "P3").unwrap();
    writeln!(writer, "{} {}", image_width, image_height).unwrap();
    writeln!(writer, "255").unwrap();

    for j in (0..image_height).rev() {
        eprint!("\rScanlines remaining: {} ", j);
        for i in 0..image_width {
            let mut pixel_color = Color::new(0.0, 0.0, 0.0); // Couleur initiale : noir.
            for _ in 0..samples_per_pixel {
                let u = (i as f64 + common::random_double()) / (image_width - 1) as f64;
                let v = (j as f64 + common::random_double()) / (image_height - 1) as f64;
                let r = cam.get_ray(u, v);
                pixel_color += ray_color(&r, world, max_depth); // Accumule les couleurs pour antialiasing.
            }
            color::write_color(&mut writer, pixel_color, samples_per_pixel);
        }
    }
    eprintln!("\nDone writing to {}", filename);
}

/// Scène 1 : Une sphère rouge
fn scene_with_sphere() -> HittableList {
    let mut world = HittableList::new();

    // Sphère rouge
    let sphere_material = Rc::new(Lambertian::new(Color::new(0.7, 0.3, 0.3)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 0.0, -1.0), // Position de la sphère
        0.5,                         // Rayon
        sphere_material,
    )));

    world
}

/// Scène 2 : Un cube bleu et un plan gris
fn scene_with_cube_and_plane() -> HittableList {
    let mut world = HittableList::new();

    // Plan plat gris
    let plane_material = Rc::new(Lambertian::new(Color::new(0.8, 0.8, 0.8)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -100.5, -1.0), // Simulé par une grande sphère
        100.0,
        plane_material,
    )));

    // Cube bleu
    let cube_material = Rc::new(Lambertian::new(Color::new(0.3, 0.7, 0.9)));
    world.add(Box::new(Cube::new(
        Point3::new(-0.5, 0.0, -1.5), // Coin inférieur gauche
        Point3::new(0.5, 1.0, -0.5),  // Coin supérieur droit
        cube_material,
    )));

    world
}

/// Scène 3 : Une sphère, un cube, un cylindre et un plan plat
fn scene_with_all_objects() -> HittableList {
    let mut world = HittableList::new();

    // Plan plat gris
    let plane_material = Rc::new(Lambertian::new(Color::new(0.8, 0.8, 0.8)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -100.5, -1.0), // Grand plan simulé
        100.0,
        plane_material,
    )));

    // Sphère rouge
    let sphere_material = Rc::new(Lambertian::new(Color::new(0.7, 0.3, 0.3)));
    world.add(Box::new(Sphere::new(
        Point3::new(-1.0, 0.5, -1.0), // Position
        0.5,                         // Rayon
        sphere_material,
    )));

    // Cube bleu
    let cube_material = Rc::new(Lambertian::new(Color::new(0.3, 0.7, 0.9)));
    world.add(Box::new(Cube::new(
        Point3::new(0.0, 0.0, -2.0),  // Coin inférieur gauche
        Point3::new(1.0, 1.0, -1.0), // Coin supérieur droit
        cube_material,
    )));

    // Cylindre vert
    let cylinder_material = Rc::new(Lambertian::new(Color::new(0.3, 0.9, 0.3)));
    world.add(Box::new(Cylinder::new(
        Point3::new(1.0, 0.0, -1.0), // Base du cylindre
        1.0,                         // Hauteur
        0.5,                         // Rayon
        cylinder_material,
    )));

    world
}
fn main() {
    // Paramètres de l'image
    const ASPECT_RATIO: f64 = 16.0 / 9.0;
    const IMAGE_WIDTH: i32 = 400;
    const IMAGE_HEIGHT: i32 = (IMAGE_WIDTH as f64 / ASPECT_RATIO) as i32;
    const SAMPLES_PER_PIXEL: i32 = 100;
    const MAX_DEPTH: i32 = 50;

    // Configuration de la caméra
    let lookfrom = Point3::new(3.0, 3.0, 2.0);
    let lookat = Point3::new(0.0, 0.0, -1.0);
    let vup = Vec3::new(0.0, 1.0, 0.0);
    let dist_to_focus = (lookfrom - lookat).length();
    let aperture = 0.0;

    let cam = Camera::new(lookfrom, lookat, vup, 20.0, ASPECT_RATIO, aperture, dist_to_focus);

    // Scène 1 : Une sphère
    let sphere_world = scene_with_sphere();
    render_scene(
        "sphere.ppm",
        &sphere_world,
        &cam,
        IMAGE_WIDTH,
        IMAGE_HEIGHT,
        SAMPLES_PER_PIXEL,
        MAX_DEPTH,
    );

    // Scène 2 : Un cube et un plan
    let cube_plane_world = scene_with_cube_and_plane();
    render_scene(
        "cube_plane.ppm",
        &cube_plane_world,
        &cam,
        IMAGE_WIDTH,
        IMAGE_HEIGHT,
        SAMPLES_PER_PIXEL,
        MAX_DEPTH,
    );

    // Scène 3 : Tous les objets
    let all_objects_world = scene_with_all_objects();
    render_scene(
        "all_objects.ppm",
        &all_objects_world,
        &cam,
        IMAGE_WIDTH,
        IMAGE_HEIGHT,
        SAMPLES_PER_PIXEL,
        MAX_DEPTH,
    );
}
