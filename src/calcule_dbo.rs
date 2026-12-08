use ndarray::Array2;
use ndarray::Array3;

/*TODO IMPORT THE FIXED ARRAY FROM CLASS Inventory with data immuable*/
struct calcule_dbo{
    letter: char,
    fixed_array_dao: Array2<char>,
    muted_array: Array3<char>,
}

impl calcule_dbo{
    // DEFAULT CONTRUCTOR
    fn new(array: Vec<char>, letter: char) -> calcule_dbo{
        calcule_dbo{
            array,
            letter,
        }

    }

    /* TODO using arrayBasical from class dao to arrayCalcule
       choisir if assignement in this class or in dao class*/
    pub fn import_fixed_dao(&self) -> Array2<char> {
        self.fixed_array_dao;
        println!(self.fixed_array_dao);
    }

}

#[cfg(test)]

    #[test]
    fn test_fixed_dao() {
       /*TODO TESTING OUTPUT OF FIXED ARRAY fixed_array_dao
         FOR NUMERICAL CALCULE IN INPUT FROM DOM*/
        println!(self.fixed_array_dao);
    }