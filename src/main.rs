use serde::Deserialize;
use clap::Parser;

#[derive(Deserialize)]
struct Story {
    title: String,
    url: Option<String>,
    score: u32,
    by: String,
    descendants: u32,
}

#[derive(Parser, Debug)]
#[command(version, about, long_about=None)]
struct Args {
    #[arg(short, long, default_value="top")]
    sort: String,
}

fn main() {

    let args = Args::parse();

    let type_of_story = args.sort;

    let client = reqwest::blocking::Client::new();

    println!("Here are the {} stories at Hacker News today!", type_of_story);

    let top_ids: Vec<u64> = client
        .get(format!("https://hacker-news.firebaseio.com/v0/{type_of_story}stories.json"))
        .send()
        .expect("Failed to fetch top stories")
        .json()
        .expect("Failed to parse story IDs");

    for (i, id) in top_ids.iter().take(10).enumerate() {
        let url = format!("https://hacker-news.firebaseio.com/v0/item/{id}.json");

        let story: Story = client
            .get(&url)
            .send()
            .expect("Failed to fetch story")
            .json()
            .expect("Failed to parse story");

        let link = story.url.as_deref().unwrap_or("(no URL)");
        println!("{}. {} ({} points by {})", i + 1, story.title, story.score, story.by);
        println!("   {}", link);
	println!("   {} Comments\n", story.descendants)
    }
}