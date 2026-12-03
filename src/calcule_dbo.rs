struct calcule_dbo{
    arrayBasically: Vec<char>,
    letter: char,
    arrayCalcule: Vec<char>,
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


}