struct Perceptron {
    inputs: Vec<i8>,
    weights: Vec<i8>,
    bias: f32,
    bias_weight: f32,
}
impl Perceptron {
    pub fn new(inputs: Vec<i8>, weights: Vec<i8>, bias_weight: f32) -> Self {
        let bias = 1.0 * bias_weight;
        Self {
            inputs,
            weights,
            bias,
            bias_weight,
        }
    }
    pub fn sum(inputs: Vec<i8>, weights: Vec<i8>, bias: f32) -> i32 {
        let mut total: i32 = bias as i32;
        let mut i = 0;
        while i < inputs.len() {
            total += (inputs[i] as i32) * (weights[i] as i32);
            i += 1;
        }
        total
    }
    pub fn relu(output: i32) -> i32 {
        output.max(0)
    }
}
fn main() {
    let p = Perceptron::new(vec![1, 0, 1], vec![1, 1, 1], 0.5);
}
