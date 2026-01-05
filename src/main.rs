use std::io;
fn main() {
    println!("Enter your weight in Kg!");
    let mut weight = String::new();
    io::stdin().read_line(&mut weight).unwrap();
    weight = weight.trim().to_string();
    println!("Enter Your height in Metres");
    let mut height = String::new();
    io::stdin()
        .read_line(&mut height)
        .expect("Wrong Input!\n try Again");
    height = height.trim().to_string();
    let bmi = calculate_bmi(&weight, &height);
    println!("Yout BMI is  {:.2}", bmi);
}
fn calculate_bmi(weight: &str, height: &str) -> f64 {
    let w: f64 = weight.parse().expect("Invalid weight");
    let h: f64 = height.parse().expect("Invalid height");
    w / (h * h)
    //weight / (height * height)
}

//todo build a simple frontend and host it (maybe on vercel) so as to do the conversions on a ui
