pub struct Perceptron {
    //got the inputs outa' here 'cuz they don't belong to the Perceptron
    weights: Vec<f32>,
    bias: f32, //bias still here 'cuz it's described in the "constructor" (always being 1)
    bias_weight: f32,
}
impl Perceptron {
    pub fn new(weights: Vec<f32>, bias_weight: f32) -> Self {
        let bias = 1.0 * bias_weight;
        Self {
            weights,
            bias,
            bias_weight,
        }
    }
    // Easyer passing function for cleaner call in the main function
    //  -> we call all the Perceptron-related functions here to clean the main
    pub fn forward(&self, inputs: &[f32]) -> f32 {
        Self::relu(self.sum(inputs))
    }
    pub fn sum(&self, inputs: &[f32]) -> f32 {
        let mut total: f32 = self.bias;
        let mut i = 0;
        while i < inputs.len() {
            total += (inputs[i]) * (self.weights[i]);
            i += 1;
        }
        total
    }
    pub fn relu(output: f32) -> f32 {
        output.max(0.0)
    }
}
