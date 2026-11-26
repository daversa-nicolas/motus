use std::fs::File;
use std::io::{ BufReader};
use quick_xml::Reader;
use quick_xml::{events::Event};
use quick_xml::events::Event::Eof;

struct StringDao{
    fields:  String,
}





impl StringDao{


    pub fn new(str: String) -> StringDao {
        StringDao{
            fields: str,
        }
    }

    /*OPEN FILE DAO IN RUST in buffering mode
    • Optimisation des performances : Lorsqu'un programme (en Python, C, etc.)
     ou le système d'exploitation ouvre et lit/écrit un fichier,
      il n'accède pas au disque (SSD/HDD) à chaque caractère ou petite
      ligne (ce qui serait très lent). La mémoire tampon : Les données
      transitent par un buffer en RAM. Par exemple,
       une commande write() copie d'abord les données dans
        le buffer ; le système se charge ensuite d'écrire
         le tout sur le disque en hidden lorsque
         le buffer est plein ou que le fichier est fermé.
         Instead of calling File::open_buffered(...),
         use BufReader::new(File::open(...)?):*/
    fn open()->std::io::Result<()> {
        let f = File::open("../assets/mots-series.xml")?;
        let buf_reader = BufReader::new(f);
        // reader.capacity() returns the internal buffer size
        // (default is 8 KB)

        assert!(buf_reader.capacity() > 0);

        let mut i = 0;

        //THIS IS FILE READER
        let mut reader = Reader::from_reader(buf_reader);
        reader.config_mut().trim_text(true);
        let mut buf: Vec<u8> = Vec::new();

        /* BEST WAY USE SERDE + QUICK :
        Approach::Memory::Usage
Best For
Streaming quick-xml + Vec
Minimal memory(constant/low RAM)
---
TODO this CHOIX
Fast token scanning and manual filtering
quick-xml + serde
Moderate memory (builds data structs)
Cleanest, typed Rust data structures
----
DOM Tree (roxmltree)
Highest memory (full DOM in RAM)
with :
///// Query all <name> tags into a Vec:
    let array: Vec<&str> = doc
        .descendants()
        .filter(|n| n.has_tag_name("name"))
        .filter_map(|n| n.text())
        .collect();///
Querying arbitrary tags, XPath, and parent/child navigation*/

        loop {
            match reader.read_event_into(&mut buf) {

                //TESTING HANDLING ERROR POSITION CURSOR
                Err(e) => panic!("Error at position {}: {:?}", reader.buffer_position(), e),

                //EXIT FILE OR :  quick_xml::events::Event::Eof
                Ok(Eof) => break,

                /*SEARCH BY MATCH TAGS: if you plan to handle multiple different XML tags
                 ("mot", "title", "serie", etc.):
                Start tags: inner match on tag name*/
                Ok(Event::Start(ref e)) => {
                    match e.name().as_ref() {
                        "mot" => println!("attributes values: {:?}",
                                          e.attributes()
                                              .map(|a| a.unwrap().value)
                                              .collect::<Vec<_>>()),
                        "name" => {
                            i = i + 1;

                        }
                        // <--- Inner match ends HERE with covering `_`
                        _ => (),
                    }
                }
                // <--- match ends HERE with covering `_`
                _ => (),
            }
            buf.clear();
        }

        /*Self::function(...)
              Calling an associated (static) function
              on the type
              Self::split_string(...)
              self.method(...)
              Calling a method on an instance*/
        let word = Self::split_string("testig string");
        println!("{:?}", word);
        Ok(())
    }

        /*ASSIGEMENT METHOD TO  MLTIDIMARRAY OF DATA AFTER SPITTING STRING SINGLE FIELD
        */

        fn split_string(stringJson: &str) -> Vec<&str> {
            /*DDEFINED A ARRAY VARIABLR TYPE w TO OUTOUP*/
            let w: Vec<&str> = stringJson.split(' ').collect();
            // OUTPUT
            w
        }

        /*METHOD OUTPUT INTERELY ARRAY DAO*/

    }



    // testing Outside impl (at the bottom)
    // Yes
    // Standard Rust convention across all official crates an

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_split_only() {
            let word = StringDao::split_string("testig string");
            println!("{:?}", word);

            // Assert the expected outcome to ensure correctness automatically
            assert_eq!(word, vec!["testig", "string"]);
        }






    }