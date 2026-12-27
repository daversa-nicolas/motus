use std::ffi::c_void;
/*.f() method on dimension tuples (like (20, 6, 1)) is an
 extension method provided by the ShapeBuilder trait in
  the ndarray crate.*/
use ndarray::{array, Array2, ShapeBuilder};
use ndarray::Array3;
/*IMPORT THE FIXED ARRAY FROM CLASS Inventory with data immuable: use crate*/
use crate::dao::Inventory;
/*IMPORT THE MUTABLE INPUT ARRAY FROM CLASS Lettre with data muable: use crate
In Rust, src/lib.rs is the crate root (represented by crate). It is not
a submodule named lib.
*/
use crate::*;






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
 Default CONSTRUCTOR  trait only OUTSIDE CLASS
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



    pub fn import_fixed_dao(&self) -> &Array2<char> {

        /* phase 1: Create empty instance (zero heap overhead)
        USED #[serde(Default)]*/
        let mut inventory = Inventory::default();

        // phase 2: redim field array , that initialise in defaul (0,0)
        /*NOTE : 7 ELEMENT ROWS and 6 LEN OF WORD COLUMN*/
        inventory.open_with_serde((7,6)).expect("Failed to open inventory");

        println!("ARRAY LEN OF ALL ELEMENT : {}", inventory.get_array().len());
        self.inventory.get_array()

    }



    // pub fn comparing_array3(&self) ->Self   {
    //     self.muted_array;
    // }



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