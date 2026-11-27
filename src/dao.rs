use std::fs::File;
use std::io::{ BufReader};
use quick_xml::Reader;
use quick_xml::{events::Event};
use quick_xml::events::Event::Eof;
use serde_xml_rs:: {from_str, from_reader, to_string};
use serde::{Deserialize,Serialize};


/*SCHEMA XML -> Rust
NOTE:need rename inventory, because in Rust
struct is always upprcase, so will mismatshc when
you serialise (= transfer Struct Rust --> XML)
- in any case you need always same name of fields
too when will serialise*/
#[derive(Deserialize, Serialize,Debug)]
#[serde(rename = "inventory")]
struct Inventory{
    #[serde(rename = "mot",default)]
    mots:  Vec<Mot>,
}

#[derive(Deserialize, Serialize,Debug)]
struct Mot{
    #[serde(rename = "@id")]
    id:  String,
    /*case of same name tags xml= name fields Rust,
    no need modify name #serde(rename= ...*/
    name: String,
}

impl Inventory{

    /*IT S CONTRUCTOR*/
    pub fn new(str: String) -> Inventory {
        Inventory{
            mots: vec![Mot{id: "1".to_string(), name: str}],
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
    fn open_with_serde()-> Result<(), Box<dyn std::error::Error>>{
        let f = File::open("../assets/mots-series.xml")?;
        let buf_reader = BufReader::new(f);
        // reader.capacity() returns the internal buffer size
        // (default is 8 KB)

        assert!(buf_reader.capacity() > 0);

        let mut i = 0;

        //THIS IS FILE READER is have same struct Inventory
        let inventory: Inventory = quick_xml::de::from_reader(buf_reader)?;

        /*
        THIS READER WITHOUR QUICK XML LIBRARY
        let mut reader = Reader::from_reader(buf_reader);
        reader.config_mut().trim_text(true);
        let mut buf: Vec<u8> = Vec::new();*/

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

        /*QUICK XML + SERDE access directy to i-eme field of XML Schema*/
        loop {
                let streme = &inventory.mots[i].name;
                println!("{}", streme);
                //TODO TESTING ON VALUE INPUT FROM XML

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
            let word = Inventory::split_string("testig string");
            println!("{:?}", word);

            // Assert the expected outcome to ensure correctness automatically
            assert_eq!(word, vec!["testig", "string"]);
        }
        // NO ARGUMENT IN TESTING
        // TODO REVIDE TESTING field
        #[test]
        fn test_field (){
            let inventory: Inventory = quick_xml::de::from_reader(buf_reader)?;
            assert_eq!(inventory.mots[0].name, "risque");
        }






    }