fn main() {
    struct PersoInfo {
     name: String,
     age: i32,
    }

    impl PersoInfo {
        fn hey_shawty(self) -> String {
            self.name
    }
    }

    
    println!("Hello, world!");

    let mark = PersoInfo {
        name: String::from("Mark"),
        age: 16
    };


     fn ne_grows(person: &PersoInfo) -> Option<i32> {
        Some(person.age + 1)
     }

    let next_age = ne_grows(&mark); // Pass `&mark` and end with `;`
    println!("Next age: {:?}", next_age.unwrap()); // Prints: Next age: Some(17) but when you add unwrap() then the Some is never printed 


    let years = [mark.age, 13, 14, 15, 16];

    let ni = (mark.age, 13, 14, 15, 16);

    let (bob, bib, booob, boob, m) = ni;

    println!("{:?},{:?},{:?},{:?},{:?}", bob, bib, booob, boob, m);

    let (bob, _, _, _, _) = ni;

    println!("{:?}", bob);

    
    let (younger_teen, older_teen) = years.split_at(4);

    println!("{:?}, {:?}, {}", younger_teen, older_teen, mark.hey_shawty());

    

    println!("{:?}", years);

    let b = 90;
    println!("{}", b);

    let b = b + 12;

    println!("{}", b);
    let scores = vec![90, 85, 100];

    // Read-only loop
    for score in &scores {
        println!("Score: {}", score);
    }

    //yo

}
