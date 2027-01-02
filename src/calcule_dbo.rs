use std::ffi::c_void;
/*.f() method on dimension tuples (like (20, 6, 1)) is an
 extension method provided by the ShapeBuilder trait in
  the ndarray crate.*/
use ndarray::{array, Array2, ShapeBuilder, s};
use ndarray::Array3;
/*IMPORT THE FIXED ARRAY FROM CLASS Inventory with data immuable: use crate*/
use crate::dao::Inventory;
/*IMPORT THE MUTABLE INPUT ARRAY FROM CLASS Lettre with data muable: use crate
In Rust, src/lib.rs is the crate root (represented by crate). It is not
a submodule named lib.
*/
use crate::*;
use ndarray::aview1;





#[wasm_bindgen]
pub struct CalculeDbo{
    letter: char,
    /*ALREADY INITIALISED fixed array_dao in dim IN Inventory class constructor
    NOT NEED HERE AS FIELD
    fixed_array_dao: Array2<char>,
    */
    muted_array: Array3<char>,
    inventory: Inventory,
}

/* HERE ONLY  THE DEFAULT CONSTRUCTOR :
 impl Default for CalculeDbo is a trait
 implementation block, not a general class method block;
 YOU CAN TOO DISTINGUISCING THE DEFAULT CONSTRUCTOR
 new ( in named ) and COMPLETLELY CONSTRUCTOR completely_new (
 named in distinguished mode ) to HAVE THE CALLING TO ONLY ONE CONSTRUCTOR
 : NO OVERLOADING EXISTING IN RUST.
 Default CONSTRUCTOR  trait only OUTSIDE CLASS CalculeDbo
 */

impl Default for CalculeDbo {
    // Zero-argument default constructor
    fn default() -> Self {
        CalculeDbo {
            letter: ' ',
            muted_array: Array3::default((20, 6, 1).f()),
            inventory: Inventory::default(),
        }
    }
}

// BLOCK 1 of SAME CLASS CalculeDbo: using only RUST FUNCTIONS, OBJETS AND FIELDS
impl CalculeDbo{

    // CONSTRUCTOR COMPLETELY IN CLASS
    fn new(muted_array: Array3<char>, letter: char, inventory: Inventory) -> CalculeDbo{
        CalculeDbo {
            muted_array,
            letter,
            inventory,
        }
    }

    /* TODO using arrayBasical from class dao to arrayCalcule
    choix  assignement  in dao class,
    REFACTORING NEED BETTERS INSTANCE, DECLARING IN TO NEAR
    WHERE USING FIRST ARRAY fixed_array_mots*/



    pub fn import_fixed_dao(&mut self) -> &Array2<char> {

        /* phase 1: Create empty instance (zero heap overhead)
        USED #[serde(Default)]*/
        let mut inventory = Inventory::default();

        // phase 2: redim field array , that initialise in defaul (0,0)
        /*NOTE : 7 ELEMENT ROWS and 6 LEN OF WORD COLUMN*/
        inventory.open_with_serde((7,6)).expect("Failed to open inventory");

        println!("ARRAY LEN OF ALL ELEMENT : {}", inventory.get_array().len());
        self.inventory.get_array()

    }

}


// BLOCK 2 of SAME CLASS CalculeDbo: export and called from TypeScript
#[wasm_bindgen]
impl CalculeDbo {
    #[wasm_bindgen(constructor)]
    pub fn new_default() -> CalculeDbo {
        CalculeDbo::default()
    }


    /* CREATING A 3 DIM ARRAY TO ASSIGNEMENT THE ONE DIM ARRAY ONE DIM FROM DOM :
       MAKE THIS IN CALCULE_DAO CLASS
       NOT NEED Create empty instance (zero heap overhead)
       BUT IMPORT AND INSTANCED OBJECT BY REF &mut self*/
    pub fn import_array1_to_calculearray3(&mut self, lettre: &Lettres) -> Vec<String> {
        /*10 ROWS - 6 COLUMNS - 4 3DIM*/
        let mut muted_array = Array3::<char>::default((10, 6, 4).f());

        ///get_array_rust from lib
        /* phase 1: NOT NEED Create empty instance (zero heap overhead)
           BUT IMPORT AND INSTANCED OBJECT BY REF &mut self*/
        let array1 = lettre.get_array_rust();

        /* phase 2: ONE DIM ARRAY TEMPORARY get_array_rust from lib that is FROM DOM
        const lettreObject = new Lettres("Atest", "Btest", arrayLettre); IN TS
        */
        // lettre.get_array_rust();

        // TODO MAKE A TESTING FROM lettre.get_array_rust();

        /* ASSIGNEMENT TO ARRAY3 FROM lettre.get_array_rust()
        ONLY 2 DIM WILL BE MODIFY, 6 COLUMN to 2 DIM (0, .., 0)
        THE REST STAY AS THEY WERE :
        ndarray::aview1 creates a 1D ArrayView1<char> over
        a standard Rust slice or array reference  ELSE
        MISMATCH TYPE :
        .assign(...) method in ndarray ->requires<-
         another ndarray array or view
        (specifically implementing AsArray / ArrayRef),
         not a standard Rust fixed-size array [char; 6]
        Do not add an extra & in front of lettre.get_array_rust():
        IT'S ALREADY A REFERENCE IN pub fn get_array_rust(&self) -> &[char; 6]
        IN lib.rs
        */
        muted_array.slice_mut(s![0, .., 0])
            .assign(&aview1(lettre.get_array_rust()));

        // SIMPLY DYNAMIC ARRAY IN RUST : TEMPORARY USE FOR EXPORT IN WASM STRING
        let mut temp_array : Vec <String> = Vec::new();
        let mut i = 0;
        loop {

            temp_array.push(muted_array[[i, 0, 0]].to_string());

            i=i+1;

            if i==6{
                break;
            }

        }
        /*1 OPTION - EVALUATE ONLY  ONE VALUE EACH
        vec!["elem1".to_string() ,"elem2      ".to_string(), "elem3".to_string()]
        2 OPTION - BETTER OUTPUT IN WASM INTERELY ARRAY ONE DIM , IT'S POSSIBLE :
        */
        temp_array


        /*TODO TESTING OF temp_array OUTPUT IN WASM*/
    }

}











 /**TESTING OUTSIDE CLASS, OUTPUT OF FIXED ARRAY fixed_array_dao
 FOR NUMERICAL CALCULE IN INPUT FROM DOM*/

#[cfg(test)]

    #[test]
    fn test_fixed_dao() {

        use crate::dao::Inventory;
           /*TESTING OUTPUT OF FIXED ARRAY fixed_array_dao
         FOR NUMERICAL CALCULE IN INPUT FROM DOM*/

        /* phase 1: Create empty instance (zero heap overhead)
           USED #[serde(Default)]*/
        let mut inventory = Inventory::default();

        // phase 2: redim field array , that initialise in defaul (0,0)
        inventory.open_with_serde((7,6)).expect("Failed to open inventory");

        println!("ARRAY LEN OF ALL ELEMENT : {}", inventory.get_array().len());
        inventory.get_array();

        /*EXPECTED :
        ARRAY LEN OF ALL ELEMENT : 42
        ARRAY LEN ELEMENT [1,1]: c
        ARRAY LEN ELEMENT [1,2]: t
        ARRAY LEN ELEMENT [1,3]: u
        test calcule_dbo::test_fixed_dao ... ok

        test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s

        */
        println!("ARRAY LEN ELEMENT [1,1]: {}", inventory.get_array()[[1,1]]);
        println!("ARRAY LEN ELEMENT [1,2]: {}", inventory.get_array()[[1,2]]);
        println!("ARRAY LEN ELEMENT [1,3]: {}", inventory.get_array()[[1,3]]);
        assert_eq!(inventory.get_array()[[1,1]], 'c');

    }