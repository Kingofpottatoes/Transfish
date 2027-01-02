use micrograd_rs::prelude::*;

fn main() {
    let data = std::fs::read_to_string("data/v3.csv").expect("failed to read the data file");
    let mut dataset = Vec::new();
    let lines = data.lines();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let line_data = line
            .split(',')
            .map(|v| v.parse::<f32>().expect("unparsable item"))
            .collect::<Vec<f32>>();
        dataset.push((
            [line_data[0], line_data[1], line_data[2], line_data[3]],
            line_data[4],
        ));
    }
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for (features, result) in &dataset {
        xs.extend_from_slice(features);
        ys.push(*result);
    }
    let n = dataset.len();
    let x = Var::new(Tensor::from_vec(xs, [n, 4]));
    let y = Var::new(Tensor::from_vec(ys, [n, 1]));
    let model = Sequential::new(vec![Box::new(Linear::new(4, 1)), Box::new(Sigmoid)]);
    let mut adam = Adam::new(model.parameters(), 0.001);
    for i in 0..10000 {
        let pred = model.forward(&x);
        let loss = bce_loss(&pred, &y);
        adam.zero_grad();
        loss.backward();
        adam.step();
        if i % 200 == 0 {
            println!("loss:{}", loss.data().data()[0])
        }
    }
    for (name, param) in model.named_parameters().iter() {
        if name.ends_with("weight") {
            for i in 0..4 {
                print!("{} ", param.data().get([i, 0]) * 400.0)
            }
            println!();
        }
        if name.ends_with("bias") {
            println!("{} ", param.data().get([0, 0]) * 400.0)
        }
    }
}
