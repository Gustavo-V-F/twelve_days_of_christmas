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
        let ord = if day == 1 {
           "st"
        } else if day > 1 && day <4 {
           "nd"
        } else {
           "th"
        };

        println!("On the {day}{ord} day of Christmas,\nMy true love sent to me,");
        
        for (line, verse) in verses[..day].iter().rev().enumerate() {
            let gift = day - line;
            let gift = if gift == 1 && day == 1 {
               "A"
            } else if gift == 1 {
               "And a"
            } else {
               &gift.to_string()
            };

            println!("{gift} {verse}");
        }
        println!();
    }
}

