
mod geometria;
mod iluminacao;
fn main() {
    const screenWidth : u32 = 800;
    const screenHeight : u32 = 450;
                          
    let mut cubePosition : (f64,f64)= (screenWidth/4 as f64, screenHeight/2 as f64);
    let mut cylinderPosition : (f64,f64)= (screenWidth+(0.2*screenWidth) as f64, screenHeight/2 as f64);
    let mut spherePosition : (f64,f64)= (screenWidth+(0.2*screenWidth) as f64, screenHeight/2 as f64);
    let mut sunPosition: (f64,f64)= (-(0.2*screenWidth) as f64, screenHeight/2 as f64);
    let mut moonPosition: (f64,f64)= (-(0.2*screenWidth) as f64, screenHeight/2 as f64);

    

    
}
