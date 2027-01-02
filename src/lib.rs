mod dao;
mod calcule_dbo;
use wasm_bindgen::prelude::*;
use std::clone::Clone;
use quick_xml::SeError::NonEncodable;
/*
Le problème vient de wasm-bindgen : [String; 126]
 n'est pas un type directement pris en charge pour
  un champ d'une structure exportée avec #[wasm_bindgen].
Tu peux conserver ton tableau en Rust, mais -->> il faut distinguer
 les champs internes des champs exposés à JavaScript.*/

// avec wasm-binggen les champs sont expose'

pub struct LettresInner {
    lettre: String,
    lettre2: String,
    /*If you specifically need a fixed-size [String; 126],
     you can keep it in a separate, non-exported Rust struct
     and expose only methods through wasm-bindgen.*/
    array_rust: [char; 6],
}

#[wasm_bindgen]
pub struct Lettres{
    inner: LettresInner,
}

/* l'erreur expected [String; 126],
but found () ne correspond pas au comportement normal de std::array::from_fn.
 Et puisque cargo check réussit, il est très probable que RustRover
 affiche une erreur d'analyse incorrecte ou obsolète.*/


// BLOCK 1 : WASM-exposed methods (accessible from
// TypeScript)
// IMPLEMENTING METHODS OF CLASS LETTRE
#[wasm_bindgen]
impl Lettres {

    /*So FROM WASM THE DUMMY ARGUMENT ARRAY A
    WASM ARRAY Vec<> as ArrayList mutable    */

    #[wasm_bindgen(constructor)]
    pub fn new(lettre: String, lettre2: String, list_letters: Vec<String>) -> Self {
        /*the field list_letters: [String; 6] must be initialized with a fixed-size array of Strings */
        /*Option A: Using std::array::from_fn (Safe with any vector length)
        Takes items from the vector, filling missing elements with empty strings:
        let mut iter = list_letters.into_iter();
        let array: [String; 6] = std::array::from_fn(|_| iter.next().unwrap_or_default()); */

        /*Option B: Using try_into() (When the vector is guaranteed or expected to be length 6)*/
        /*list letters is an array from WASM : need maybe to initialised in Rust
        array arra_rust as fields of class Lettres:
        let array_rust: [String; 6] = list_letters
            .try_into()
            .unwrap_or_else(|_| std::array::from_fn(|_| String::new()));
        */

        /*2. Initialize array with Default / Empty Values
        If array is an internal buffer initialized to empty strings regardless of list_letters:*/

        /*TO HAVE INTERNAL CHAR ARRAY IN RUST  CONVERT EN INTERNAL IN CONSTRUCTOR
        FROM STRING TO CHAR*/
        let mut chars = ['\0'; 6]; // this is an empty array one dim temp
        let mut i: usize  = 0;
        // a lazy iterator pipeline that yields up to
        // 6 tuples of (index, &String) when polled.

        /* creating var objet to move next item iter<String>

        */
        let mut iter = list_letters.iter().take(6);

        // iteration until the end of the iterator
        // the condition of  iter.next is true at Some(s)

        //If there is an item available, it returns Some(item).
        // •
        // When there are no more items (the iterator is finished or
        // reached its limit with .take(6)), it returns None.
        /*
        In the next iteration, iter.next() is called again one string,
        binding the next item to s.
        When iter.next() finally returns None,
        the pattern Some(s) does not match,
        and the loop stops :*/
        while let Some(s) = iter.next() {
            /* CAN USIGN TOO THE CONDITION AND EXPLITIFI
            INDICATE THE INDEX OF THE ARRAY

            if let Some(s) = list_letters.get(i) {
                chars[i] = s.chars().next().unwrap_or(' ');
            }
             */
            // THIS CONVERT PRECILELY A STRING FROM WASM TO CHAR IN RUST
            chars[i] = s.chars().next().unwrap_or(' ');

            i = i + 1;

        }

        /*CAN USING TOO do ... loop iteration :
        loop {
            if let Some(s)=iter.next() {
                    // 's' is extracted from Some and used here
                    // and BUILDING THE ARRAT CHAR RUST
                    chars[i] = s.chars().next().unwrap_or(' ');
                    i = i + 1;
                }
                else if Some(s) = None {
                    // No more elements so exit the loop
                    break;
                }
            }
        }
        */

        Lettres {
            inner: LettresInner {
                lettre,
                lettre2,
                array_rust: chars,
            },
        }
    }


    pub fn get_lettre2(&self) -> String {

        self.inner.lettre2.clone()
    }

    // comment TODO
    pub fn get_lettre(&self) -> String {
        println!("get lettre");

        self.inner.lettre.clone()
    }

    /* 3 DIM ARRAY TO ASSIGNEMENT THE ONE DIM ARRAY ONE DIM FROM DOM : MAKE THIS IN CALCULE_DAO CLASS*/

    /* OUTPUT OF ARRAY TESTED WITHOUT ERROR */
    /*(Vec<String> with .to_vec()) whenever
     you want -> Wasm (PKG) -> TYPESCRIPT to receive the full array.
     THIS IS ONE DIM ARRAY array_rust: [String; 6] FROM DOM :
     const lettreObject = new Lettres("Atest", "Btest", arrayLettre);
     Internal Rust (no #[wasm_bindgen] attribute)
     &[char,6] dummy argument by ref.
     */
}



// 2. Pure Rust methods (INTERNAL ONLY, not exposed to JS/Wasm)
// IS THIS THE SAME CLASS  Lettres BUT DIVISED IN TWO BLOCS
impl Lettres {

    pub fn get_array_rust(&self) -> &[char; 6]{
        println!("get list_letters");
        println!("ARRAY RUST {:?}", self.inner.array_rust);
        &self.inner.array_rust
    }




}






#[wasm_bindgen]
pub fn hello() -> String {
    "Hello, world!".to_string()
}
