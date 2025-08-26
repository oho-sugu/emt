use clap::Parser;
use rustylms::{chat::Chat, lmsserver::LMSServer};
use std::io::{self, BufRead};

// emt cli LLM interface for line base text processing
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]

struct Args {
    /// User Prompt
    #[arg()]
    prompt: String,

    /// API End point
    #[arg(short, long, default_value_t = String::from("localhost:1234"))]
    server: String,

    /// AI Model
    #[arg(short, long, default_value_t = String::from("qwen/qwen3-4b-2507"))]
    model: String,

    /// Validation option. If true validate response is in input line
    #[arg(short, long, default_value_t = false)]
    validate: bool,

    /// CSV output option. Output Input string and Output string with CSV form
    #[arg(long, default_value_t = false)]
    csv: bool,
}

#[tokio::main]
pub async fn main() {
    let args = Args::parse();

    let server = LMSServer::new(format!("http://{}", args.server));

    let stdin = io::stdin();

    for line in stdin.lock().lines(){
        if let Ok(l) = line {
            let chat = Chat::new(&args.model)
                .system_prompt(
                    "次のユーザーの指示を:以降の文字列に対して実行し、最もシンプルな回答のみを返答しなさい。",
                )
                .user_prompt(format!("{}:{}",args.prompt,l));
            
            let completion = chat
                .get_completions(&server)
                .await
                .expect("Could not get completions");
            
            let message = completion.get_message().unwrap();

            if args.validate && !l.contains(&message.content) {
            } else {
                if args.csv {
                    println!("{},{}", l, message.content);
                } else {
                    println!("{}", message.content);
                }
            }
        }
    }
}
