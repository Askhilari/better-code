use std::io;

fn fibonnaci(target: u64) -> String{
    let mut output_string = String::new();
    let mut first = 0;
    let mut second = 1;
    let mut output = 0;
    let mut i = 0;

    while output<target{
        if i<=0{
            output = i;
        } else {
            output = first + second;
            first = second;
            second = output;
        }
        if output < target {
            output_string = format!("{} {}", output_string, output);
        }

        i += 1;
    }
    output_string.trim().to_string()
}


fn main(){
    println!("Enter a number");
    let mut input_text = String::new();
    io::stdin().read_line(&mut input_text).expect("Failed to read");
    let target:u64 = input_text.trim().parse().expect("Enter a number");
    let sequence = fibonnaci(target);
    println!("{}", sequence);
}
