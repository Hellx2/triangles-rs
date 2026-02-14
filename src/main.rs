use std::io::Write;

fn ask(question: &str) -> String {
    print!("{} ", question.trim());
    std::io::stdout().flush().unwrap();

    let mut answer = String::new();

    std::io::stdin().read_line(&mut answer).unwrap();

    answer
}

fn main() {
    loop {
        print!(" \x1b[1m>>>\x1b[0m ");
        std::io::stdout().flush().unwrap();

        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();

        let words: Vec<String> = input.split_whitespace().map(|x| x.to_lowercase()).collect();

        if words.is_empty() {
            break;
        }

        match words[0].as_str() {
            "help" | "?" | "man" => {
                println!("Usage:\n\topp,opposite,o (theta:float)\n\tadj,adjacent,a (theta:float)\n\thyp,hypotenuse,h (theta:float)")
            }
            "opp" | "opposite" | "o" => {
                let mut adj: Option<f64> = None;
                let mut hyp = 1.0;
                let with_hyp = loop {
                    let hyp = ask("With the hypotenuse?\x1b[1;32m");
                    print!("\x1b[0m");
                    match hyp.trim().to_lowercase().as_str() {
                        "yes" | "y" => {
                            break true;
                        }
                        "no" | "n" => {
                            break false;
                        }
                        _ => {
                            println!("\x1b[1;31mInvalid answer.\x1b[0m");
                            continue;
                        }
                    }
                };
                print!("\x1b[0m");
                if with_hyp {
                    hyp = ask("Enter the hypotenuse:\x1b[1;33m")
                        .trim()
                        .to_lowercase()
                        .parse()
                        .expect("Failed to parse input as string.");
                }
                print!("\x1b[0m");
                let with_adj = loop {
                    let adj = ask("With the adjacent?\x1b[1;32m");
                    match adj.trim().to_lowercase().as_str() {
                        "yes" | "y" => {
                            break true;
                        }
                        "no" | "n" => {
                            break false;
                        }
                        _ => {
                            println!("\x1b[1;31mInvalid answer.\x1b[0m");
                            continue;
                        }
                    }
                };
                print!("\x1b[0m");
                if with_adj {
                    adj = Some(
                        ask("Enter the adjacent:\x1b[1;33m")
                            .trim()
                            .to_lowercase()
                            .parse()
                            .expect("Failed to parse input as number."),
                    );
                }
                print!("\x1b[0m");
                println!();

                let theta: f64 = ask("Enter theta:")
                    .trim()
                    .to_lowercase()
                    .parse()
                    .expect("Failed to parse input as number.");
            }
            a => {
                eprintln!("Unknown command '{a}'!")
            }
        }
    }
}
