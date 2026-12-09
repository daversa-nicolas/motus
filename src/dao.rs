use std::fs::File;
use std::io::{ BufReader};
use serde::{Deserialize,Serialize};
use ndarray::{array, Array2, Array1};

/*SCHEMA XML -> Rust
NOTE:need rename inventory, because in Rust
struct is always uppercase, so will mismatshc when
you serialise (= transfer Struct Rust --> XML)
- in any case you need always same name of fields
too when will serialise*/

/*TODO DECIDE IF DEFAULT CONSTRUCTOR IN COMPILER CONSISTENCY OR
   DECLARING EXPLICIT CONSCTRUCTOR BY DEFAULT*/
#[derive(Deserialize, Serialize,Debug)]
#[serde(rename = "inventory")]
pub struct Inventory{
    #[serde(rename = "mot",default)]
    mots:  Vec<Mot>,
    // Serde will ignore this field in the XML schema
    #[serde(skip)]
    fixed_array_mots: Array2<char>,
}

/*NOTE PARENT inventory - CHILDREN mots NEED A SEPARATEDS struct*/
#[derive(Deserialize, Serialize,Debug)]
pub struct Mot{
    #[serde(rename = "@id")]
    id:  String,
    /*case of same name tags xml= name fields Rust,
    no need modify name #serde(rename= ...*/
    name: String,
}

impl Inventory{

    /*In Rust, an impl block is strictly a declaration area
     for associated items (fn, const, type).
      Executable statements such as let bindings cannot exist
       outside of a function */

    /*THIS IS DEFAULT CONSTRUCTOR : can using
    all fields and methods :
    this consent you instantiate an empty inventory first
    */
    impl Inventory {
        pub fn empty() -> Self {
            Self::default()
        }
    }
    /*IT S CONTRUCTOR OF CLASS Inventory no-dependecny injection from
    calcule_dbo : dims IS A TUPLE*/
    pub fn new(str: String, dims: (usize, usize)) -> Inventory {
        Inventory{
            mots: vec![Mot{id: "1".to_string(), name: str}],
            fixed_array_mots: Array2::<char>::default(dims),
        }
    }

    /*TODO: DEFINE A ARRAY TO USING IN CALCULE DBO TO INPUT THE SPLITTEN WORDS TO FIRST DIMENTION
    */
    /* NOT EXIST IN RUST MUTLIDIMENTION ARRAY:
    some SIMILARY IS VECTOR OF VECTOR :
    let mut fixed_array_mots_xlm[[char;6];7;3]]=[];
    USING LIBRARY ndarray :
    $ cargo install ndarray
    */
    /*NOT POSSIBLE AS FIELD IN CLASS INVENTORY WITHOUT THE LIST
    OF DECLARED FIELDS IN Struct : YOU NEED PUT INITIALISATION IN FUNCTION*/
    /*VOID FUNCTION*/
    pub fn create_matrix(fixed_array_dummy: &mut Array2<char>, i_rows:usize, j_column:usize, element_eme: char)  {
        fixed_array_dummy[[i_rows, j_column]]=element_eme;
    }

    pub fn split_field(&self, input_string: &str) -> Vec<char> {
                input_string.chars().collect()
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
    pub fn open_with_serde(&mut self, dims: (usize,usize))-> Result<(), Box<dyn std::error::Error>>{
        let f = File::open("src/assets/mots-series.xml")?;
        let buf_reader = BufReader::new(f);
        // reader.capacity() returns the internal buffer size
        // (default is 8 KB)

        assert!(buf_reader.capacity() > 0);

        let mut i: usize  = 0;
        let mut j: usize = 0;

        //THIS IS FILE READER is have same struct Inventory
        let mut inventory: Inventory = quick_xml::de::from_reader(buf_reader)?;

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



        // let mut fixed_array_mots = Array2::<char>::default((7, 6));

        /*NOTE ONLY FOR SERDE :
        the array initialized by Serde has size (0, 0),
        you cannot write into row i or column j
        without panicking (out of bounds):
        YOU NEED REDIMENSIONING IT*/
        inventory.fixed_array_mots=Array2::<char>::default(dims);
        /*QUICK XML + SERDE access directy to i-eme field of XML Schema*/
        while i < inventory.mots.len() {

            let streme = &inventory.mots[i].name;
            println!("{}", streme);

            //CALLING FUNCTION create_matrix TO ASSIGNMENT A SPLIT VALUE TO ARRAY
            while j < inventory.split_field(&streme).len() {
                let mut array_unix_spitted:char = inventory.split_field(&streme)[j];
                Self::create_matrix(&mut inventory.fixed_array_mots, i, j, array_unix_spitted);
                j=j+1;
            }
            j=0;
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

        /*METHODS OUTPUT FIELDS , METHODS DAO*/
        // Correct (Getter returning reference to an existing field
        // in this case instance interely instanced in fn open_with_serde):
        pub fn get_array(&self) -> &Array2<char> {
            &self.fixed_array_mots
        }




}



/*OUTSIDE INVENTORY CLASS*/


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