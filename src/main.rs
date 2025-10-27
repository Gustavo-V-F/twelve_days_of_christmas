fn main() {
    let verses = ["partridge in a pear tree.",
                  "turtle doves,",
                  "french hens,",
                  "calling birds,",
                  "gold rings,",
                  "geese a-laying,",
                  "swans a-swimming,",
                  "maids a-milking,",
                  "ladies dancing,",
                  "lords a-leaping,",
                  "pipers piping,",
                  "drummers drumming,"];

    for day in 1..=verses.len() {
        println!("On the {day}th day of Christmas,\nMy true love sent to me,");
        
        for (line, verse) in verses[..day].iter().rev().enumerate() {
            let gift = day - line;
            println!("{gift} {verse}");
        }
        println!();
    }
}

