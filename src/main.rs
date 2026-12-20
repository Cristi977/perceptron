mod perceptron;
use perceptron::Perceptron;

fn main() {
    let p = Perceptron::new(vec![1.0, 1.0, 1.0], 0.5);
    let inputs = vec![1.0, 0.0, 1.0];
    println!("{}", p.forward(&inputs))
}
