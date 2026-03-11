use quran::application::FindCombinationsUseCase;
use quran::infrastructure::JsonQuranRepository;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let target = if args.len() > 1 {
        args[1].parse::<usize>().unwrap_or(1000)
    } else {
        1000
    };

    let max_results = if args.len() > 2 {
        args[2].parse::<usize>().unwrap_or(10)
    } else {
        10
    };

    let repository = Box::new(JsonQuranRepository::new("data/quran.json".to_string()));
    let use_case = FindCombinationsUseCase::new(repository);

    match use_case.execute(target, max_results) {
        Ok(result) => {
            println!(
                "Total combinations that sum to {} verses: {}",
                target, result.total_count
            );
            println!(
                "\nShowing first {} combinations:\n",
                result.combinations.len()
            );

            for (idx, combination) in result.combinations.iter().enumerate() {
                let sum: usize = combination.iter().map(|s| s.total_verses).sum();
                println!("Combination #{} (Total: {} verses):", idx + 1, sum);
                for surah in combination {
                    println!(
                        "  - {} (Surah {}, {} verses)",
                        surah.name, surah.id, surah.total_verses
                    );
                }
                println!();
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}
