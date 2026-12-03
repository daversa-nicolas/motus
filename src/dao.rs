use std::fs::File;
use std::io::{ BufReader};
use serde_xml_rs:: {from_str, from_reader, to_string};
use serde::{Deserialize,Serialize};


/*SCHEMA XML -> Rust
NOTE:need rename inventory, because in Rust
struct is always uppercase, so will mismatshc when
you serialise (= transfer Struct Rust --> XML)
- in any case you need always same name of fields
too when will serialise*/
#[derive(Deserialize, Serialize,Debug)]
#[serde(rename = "inventory")]
struct Inventory{
    #[serde(rename = "mot",default)]
    mots:  Vec<Mot>,
}

/*NOTE PARENT inventory - CHILDREN mots NEED A SEPARATEDS struct*/
#[derive(Deserialize, Serialize,Debug)]
struct Mot{
    #[serde(rename = "@id")]
    id:  String,
    /*case of same name tags xml= name fields Rust,
    no need modify name #serde(rename= ...*/
    name: String,
}

impl Inventory{

    /*IT S CONTRUCTOR OF CLASS Inventory*/
    pub fn new(str: String) -> Inventory {
        Inventory{
            mots: vec![Mot{id: "1".to_string(), name: str}],
        }
    }

    /*TODO: DEFINE A ARRAY TO USING IN CALCULE DBO TO INPUT THE SPLITTEN WORDS TO FIRST DIMENTION
    */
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
        let f = File::open("src/assets/mots-series.xml")?;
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
        USING this CHOIX:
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
        while i < inventory.mots.len() {
                let streme = &inventory.mots[i].name;
                println!("{}", streme);
                //TODO TESTING ON VALUE INPUT FROM XML
                i=i+1;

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

        fn split_string(string_json: &str) -> Vec<&str> {
            /*DEFINED A ARRAY VARIABLR TYPE w TO OUTOUP*/
            let w: Vec<&str> = string_json.split(' ').collect();
            w

        }
        /*METHOD OUTPUT INTERELY ARRAY DAO*/

    }



    // testing Outside impl (at the bottom)
    // Yes
    // Standard Rust convention across all official crates an

    #[cfg(test)]

        #[test]
        fn test_split_only() {
            let word = Inventory::split_string("testig string");
            println!("{:?}", word);
            // Assert the expected outcome to ensure
            // correctness automatically
            assert_eq!(word, vec!["testig", "string"]);
        }

        /* NO ARGUMENT IN TESTING, NEED LITTLE REDUNDANCY OF PROGRAM IN IMPL CLASS
        NOTE LAST TESTING 2026-11-30:
        running 1 test
        this is the output of value : risque
        this is the output of value : actuel
        this is the output of value : cheval
        test dao::test_field_inventory ... ok

        test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s
        */

        #[test]
        fn test_field_inventory () {
            let f = File::open("src/assets/mots-series.xml").unwrap();
            let buf_reader = BufReader::new(f);
            let inventory: Inventory = quick_xml::de::from_reader(buf_reader).unwrap();

            let mut i: usize=0;
            loop {
                if i == 0 {
                    assert_eq!(inventory.mots[i].name, "risque");
                } else if i == 1 {
                    assert_eq!(inventory.mots[i].name, "actuel");
                } else if i == 2 {
                    assert_eq!(inventory.mots[i].name, "cheval");
                }
                println!("this is the output of value : {}", inventory.mots[i].name);

                i=i+1;
                if i == 3 {
                    break;
                }
            }

        }







