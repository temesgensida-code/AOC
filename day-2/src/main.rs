use std::collections::HashMap;
pub fn main() {
    #[allow(unused_variables)]
    let estimation=HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);
    
    

    let content = include_str!("input.txt");
    struct Distance {
        estimation: HashMap<char, usize>,
        content: String,
    }

    impl Distance {
        fn new(estimation: HashMap<char, usize>, content: String) -> Self {
            Distance {
                estimation,
                content,
            }
        }

        fn distance(&self)-> usize {
            let mut distance=0;
            let mut previous_character='r';
            for character in self.content.chars(){
                // let value = self.estimation.get(&character).unwrap();
                // let length = self.estimation.len();
                let distance_walked = |estimation: &HashMap<char, usize>| -> isize {
                    estimation[&character] as isize - estimation[&previous_character] as isize
                };
                if distance_walked(&self.estimation) < 0 {
                    distance += (distance_walked(&self.estimation) + 6) as usize;
                }else if distance_walked(&self.estimation) > 0 {
                    distance += distance_walked(&self.estimation) as usize;
                }else{
                    distance += 6;
                }
                previous_character = character;
            }
            distance
        }

        
        fn maximized_distance(&self)->usize{
            let reversed_values:Vec<char>=[ 'r','v', 'b', 'g', 'y', 'o'].to_vec();
            let mut maximized_dis=0;
            let mut dictionary=HashMap::new();
            for item in self.content.chars() {
                *dictionary.entry(item).or_insert(0) += 1;
            };
            // dictionary
            // let mut prev='r';
            for character in reversed_values.iter() {
                if dictionary.contains_key(character) {
                    maximized_dis += (dictionary[character]-1)*6;
                }
            }
            let estimation=HashMap::from([
                ('r', 0),
                ('o', 1),
                ('y', 2),
                ('g', 3),
                ('b', 4),
                ('v', 5),
            ]);
            let mut prev='r';
            for character in reversed_values.iter() {
                if dictionary.contains_key(character) {
                    let difference=estimation[character] as isize - estimation[&prev] as isize;
                    if difference < 0 {
                        maximized_dis += (difference + 6) as usize;
                    }else if difference > 0 {
                        maximized_dis += difference as usize;
                    }else{
                        maximized_dis += 6;
                    }
                    prev = *character;

                }
            }
            maximized_dis
        }
    }

    let distance = Distance::new(estimation, content.to_string());
    println!("Distance: {}", distance.distance());
    println!("Maximized Distance: {:?}", distance.maximized_distance());

}