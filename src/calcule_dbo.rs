use ndarray::Array2;
use ndarray::Array3;
use crate::dao::Inventory;
/*IMPORT THE FIXED ARRAY FROM CLASS Inventory with data immuable: use crate*/

struct Calcule_dbo{
    letter: char,
    /*ALREADY INITIALISED fixed array_dao in dim IN Inventory class constructor
    NOT NEED HERE AS FIELD
    fixed_array_dao: Array2<char>,
    */
    muted_array: Array3<char>,
    inventory: Inventory,
}

impl Calcule_dbo{

    // DEFAULT CONTRUCTOR
    fn new(muted_array: Array3<char>, letter: char, inventory: Inventory) -> Calcule_dbo{
        Calcule_dbo {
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

        // phase 1: Create empty instance (zero heap overhead)
        let mut inventory = Inventory::default();
        // phase 2: redim field array , that initialise in defaul (0,0)
        inventory.open_with_serde((7,6)).expect("Failed to open inventory");

        println!("ARRAY LEN OF ALL ELEMENT : {}", inventory.get_array().len());
        self.inventory.get_array()
    }

}


    /**TESTING OUTSIDE CLASS, OUTPUT OF FIXED ARRAY fixed_array_dao
         FOR NUMERICAL CALCULE IN INPUT FROM DOM*/

#[cfg(test)]

    #[test]
    fn test_fixed_dao() {
        use super::*;
        use crate::dao::Inventory;
           /*TODO TESTING OUTPUT OF FIXED ARRAY fixed_array_dao
         FOR NUMERICAL CALCULE IN INPUT FROM DOM*/

        let mut inventory=Inventory::new("motus_test".to_string(),(7,6));

        inventory.open_with_serde();

        // 1. Print total number of elements:
        println!("Array length (total elements): {}", inventory.get_array().len());

        // 2. Print dimensions / shape (rows, columns):
        println!("Array shape (dim):\n{:?}", inventory.get_array().dim());

        // 4. Pretty-print the array content (multi-line) #? ALL VALUE :
        println!("Array pretty content:\n{:#?}", inventory.get_array());

        //5 output only one element
        println!("Array one element : {}", inventory.get_array()[[1,1]]);


        assert_eq!(inventory.get_array()[[1,1]], 'i');
    }