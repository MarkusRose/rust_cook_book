use rand::Rng;
use std::cmp::Ordering;

fn _simple_guessing_game() {
    println!("Hello! Guess the number.");
    let chosen = rand::thread_rng().gen_range(1..=100);
    loop {
        println!("Please input your guess.");
        let mut guess = String::new();

        std::io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a number instead.");
                continue;
            }
        };

        println!("You guessed: {guess}");

        match guess.cmp(&chosen) {
            Ordering::Less => println!("Too low"),
            Ordering::Greater => println!("Too high"),
            Ordering::Equal => {
                println!("You won!");
                break;
            }
        };
    }
}

fn _data_types() {
    let mut x = 5;
    println!("The value is {x}.");
    x = 6;
    println!("The value is {x}.");
    const SECONDS_PER_DAY: i32 = 60 * 60 * 24;
    println!("{SECONDS_PER_DAY}");

    // Shadowing
    let x = 5;
    let x = x + 1;
    {
        let x = x + 2;
        println!("small scope x value {x}.");
    }
    println!("large scope x value {x}.");

    let spaces = "      ";
    let spaces = spaces.len();
    println!("Length of spaces {spaces}");

    // Data Types
    let mut test: i8 = 0;
    for i in 1..=500 {
        test += 0;
        if i % 10 == 0 {
            println!("{test}");
        }
    }

    let a = [1, 2, 3, 4, 5];
    println!("Please select an index: ");
    let mut index = String::new();
    std::io::stdin()
        .read_line(&mut index)
        .expect("Input couldn't be read");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");
    let element = a[index];
    println!("The value of the element {index} is {element}");
}

fn _fahrenheit_to_celsius(temp_f: f64) -> f64 {
    (temp_f - 32.) * 5. / 9.
}

fn _nth_fibonacci_number(n: u32) -> u32 {
    let mut fib1 = 1;
    let mut fib2 = 1;
    let mut sav;
    for count in 1..=n {
        if count == 1 || count == 2 {
            fib1 = 1;
            fib2 = 1;
            println!("{count}: {fib1}");
            continue;
        }
        sav = fib1;
        fib1 = fib1 + fib2;
        fib2 = sav;
        println!("{count}: {fib1}");
    }
    return fib1;
}

fn _twelve_days_of_xmas(day: usize) -> String {
    if day > 12 {
        return String::new();
    }
    const DAY: [&str; 12] = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "nineth",
        "tenth", "eleventh", "twelveth",
    ];
    const LYRICS: [&str; 12] = [
        "a partrige in a pear tree",
        "two turtle doves",
        "three french hens",
        "four calling birds",
        "five golden rings",
        "six geese a laying",
        "seven swans a swimming",
        "eight maids a milking",
        "nine ladies dancing",
        "ten lords a leaping",
        "eleven pipers piping",
        "twelve drummers drumming",
    ];
    let day_name = DAY[day - 1];
    let mut outstring: String =
        "On the ".to_string() + day_name + " of Christmas my true love gave to me:\n";
    for n in (0..day).rev() {
        let next_line = LYRICS[n];
        outstring = outstring
            + next_line
            + if n == 1 {
                ",\nand "
            } else if n == 0 {
                "\n"
            } else {
                ",\n"
            };
    }
    return outstring.to_string();
}

fn _run_example_functions_3() {
    let celsius_temp = _fahrenheit_to_celsius(72.);
    println!("{celsius_temp}");
    let fib_num = _nth_fibonacci_number(10);
    println!("{fib_num}");
    for day in 1..=12 {
        let daystring = _twelve_days_of_xmas(day);
        println!("{daystring}");
    }
}

fn _get_length(s: &mut String) -> usize {
    s.push_str(", k");
    s.len()
}

fn _ownership() {
    let mut a = String::from('h');
    let b = &a;
    println!("{a:?}, {b:?}");
    println!("{:p}, {:p}", &a, &b);
    println!("{:?}", _get_length(&mut a));
}

fn _read_user_input() -> String {
    // Read in user input
    let mut in_string: String = String::from("");
    std::io::stdin()
        .read_line(&mut in_string)
        .expect("Couldn't read the input");
    in_string
}

fn _read_words_into_list() {
    let in_string = _read_user_input();

    // extract words from input
    let mut word_collection: Vec<String> = vec![];
    word_collection.push(String::from(""));
    let mut latest_index: usize;
    for letter in in_string.chars() {
        if letter == '\n' {
            break;
        }
        if letter.is_whitespace() {
            if word_collection[word_collection.len() - 1].len() > 0 {
                word_collection.push(String::from(""));
            }
        } else {
            latest_index = word_collection.len() - 1;
            word_collection[latest_index].push(letter);
        }
    }
    latest_index = word_collection.len() - 1;
    if word_collection[latest_index].trim().len() == 0 {
        word_collection.pop();
    }

    println!("{:?}", word_collection);
    println!(
        "{} {}",
        word_collection[0],
        word_collection[word_collection.len() - 1]
    );
}

fn _get_first_word(in_string: &str) -> &str {
    let mut start_index = 0;
    let mut finish_index: usize = in_string.len();
    let mut is_word_found: bool = false;
    for (i, &val) in in_string.as_bytes().iter().enumerate() {
        if !val.is_ascii_whitespace() && !is_word_found {
            is_word_found = true;
            start_index = i;
        }
        if val == b' ' && is_word_found {
            finish_index = i;
            break;
        }
    }
    if is_word_found {
        &in_string[start_index..finish_index]
    } else {
        ""
    }
}

fn _get_nth_word(in_string: &str, word_num: u32) -> &str {
    let mut start_index = 0;
    let mut finish_index: usize = in_string.len();
    let mut is_word_found: bool = false;
    let mut word_count: u32 = 0;
    for (i, &val) in in_string.as_bytes().iter().enumerate() {
        if !val.is_ascii_whitespace() && !is_word_found {
            is_word_found = true;
            start_index = i;
            word_count += 1;
        }
        if val == b' ' && is_word_found {
            if word_count == word_num {
                finish_index = i;
                break;
            }
            is_word_found = false;
        }
    }
    if is_word_found {
        &in_string[start_index..finish_index]
    } else {
        ""
    }
}

#[derive(Debug)]
struct Rectangle {
    height: u64,
    width: u64,
}

impl Rectangle {
    fn area(&self) -> u64 {
        self.height * self.width
    }

    fn can_hold(&self, rect: &Self) -> bool {
        (self.width > rect.width) && (self.height > rect.height)
    }

    fn square(side: u64) -> Self {
        Self {
            height: side,
            width: side,
        }
    }
}

fn main() {
    let rect = Rectangle {
        height: 30,
        width: 40,
    };
    let rectangle_area: u64 = rect.area();
    let rect2 = Rectangle {
        height: 10,
        width: 50,
    };
    let rect3 = Rectangle {
        height: 10,
        width: 20,
    };
    println!("{}", rectangle_area);
    dbg!("{:#?}", &rect);
    println!("rect can hold rect2? {}", rect.can_hold(&rect2));
    println!("rect can hold rect3? {}", rect.can_hold(&rect3));
    dbg!("{:#?}", Rectangle::square(25));
}
