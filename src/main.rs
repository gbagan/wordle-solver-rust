use std::io::{self, Write};
use std::collections::HashMap;

fn word_coloring(word: &[u8], target: &[u8]) -> u32 {
    let mut letter_count = [0u8; 26];

    let mut result = 0;
    for (i, &c) in target.iter().enumerate() {
      if word[i] == c {
        result += 2 << (2 * i);
      } else {
        let idx = (c - b'a') as usize; 
        letter_count[idx] += 1;
      }
    }

    for (i, &c) in word.iter().enumerate() {
      if (result >> (2*i)) & 3 == 0 {
        let idx = (c - b'a') as usize;
        if letter_count[idx] > 0 {
          result += 1 << (2 * i);
          letter_count[idx] -= 1;
        }
      }
    }
    result
}

struct Solver<'a> {
    full_list: Vec<&'a str>,
    remaining: Vec<&'a str>,
}

impl<'a> Solver<'a> {
    fn motus_from_str(s: &'a str, len: usize, first_letter: u8) -> Self {
        let mut full_list = Vec::new();
        for word in s.lines() {
            let bytes = word.as_bytes();
            let word_len = bytes.len();
            if word_len == len && bytes[0] == first_letter {
                full_list.push(word);
            }
        }
        let remaining = full_list.clone();
        Self { remaining, full_list }
    }

    fn wordle_from_str(full_list_str: &'a str, wordle_str: &'a str) -> Self {
        let full_list = full_list_str.lines().collect();
        let remaining = wordle_str.lines().collect();
        Self { remaining, full_list }
    }

    fn filter(&mut self, word: &str, coloring: &str) {
        let word = word.as_bytes();
        let coloring = coloring.as_bytes().iter().rev().fold(0, |acc, &c| {
            match c {
                b'#' => 4 * acc + 2,
                b'o' => 4 * acc + 1,
                _ => 4 * acc
            }
        });
        let mut i = 0;

        while i < self.remaining.len() {
            if word_coloring(word, &self.remaining[i].as_bytes()) == coloring {
                i += 1;
            } else {
                self.remaining.swap_remove(i);
            }
        }
    }

    fn suggestion_score(&self, suggestion: &str) -> u32 {
        let mut scores: HashMap<u32, u32> = HashMap::new();
        for word in &self.remaining {
            let p = word_coloring(suggestion.as_bytes(), word.as_bytes());
            *scores.entry(p).or_insert(0) += 1;
        }
        *scores.values().max().unwrap()
    }

    fn suggestion(&self) -> &str {
        self.full_list
            .iter()
            .map(|w| (*w, self.suggestion_score(w)))
            .min_by_key(|p| p.1)
            .unwrap()
            .0
    }

}


fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() == 2 && args[1] == "wordle" {
        let content = std::fs::read_to_string("data/wordle.txt").unwrap();
        let content2 = std::fs::read_to_string("data/wordle.txt").unwrap();
        let mut solver = Solver::wordle_from_str(&content, &content2);
        run(&mut solver, 5);
        return;
    }

    let len: usize = loop {
        print!("Longueur du mot (entre 5 et 12): ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        if let Ok(_) = std::io::stdin().read_line(&mut input)
            && let Ok(n) = input.trim().parse()
            && n >= 5 && n <= 12 
        {
            break n;
        }
    };

    let first_letter = loop {
        print!("Première lettre du mot (en minuscule): ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        if let Ok(_) = std::io::stdin().read_line(&mut input)
            && let input = input.trim().as_bytes() 
            && input.len() == 1
            && input[0].is_ascii_lowercase() 
        {
            break input[0];
        }
    };
    let content = std::fs::read_to_string("data/scrabble.txt").unwrap();
    let mut solver = Solver::motus_from_str(&content, len, first_letter);
    run(&mut solver, len);
}

fn run(solver: &mut Solver, len: usize) {
    loop {
        let n = solver.remaining.len();
        if n == 0 {
            println!("Aucun mot trouvé");
            break;
        } else if n == 1 {
            println!("Le mot recherché est {}", solver.remaining[0]);
            break;
        }
        if n >= 10 {
            println!("{n} mots possibles");
        } else {
            print!("{n} mots possibles:");
            for &word in &solver.remaining {
                print!(" {word}");
            }
            println!("");
        }
        let suggestion =
            if n == 2 {
                solver.remaining[0].to_owned()
            } else {
                solver.suggestion().to_owned()
            };
        println!("Suggestion: {suggestion}"); 
        println!("Entrez la coloration (#: lettre bien placé, o: lettre mal placé, .: lettre absente");
        let coloring = loop {
            print!("> ");
            io::stdout().flush().unwrap();
            let mut input = String::new();
            if let Ok(_) = std::io::stdin().read_line(&mut input)
                && let bytes = input.trim().as_bytes() 
                && bytes.len() == len
                && bytes.iter().all(|b| matches!(b, b'#' | b'o' | b'.'))
            {
                break input;
            }
        };
        solver.filter(&suggestion, coloring.trim());
    }
}