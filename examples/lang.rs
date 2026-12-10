pub struct Obj {
    string: String,
}

enum Container<'a> {
    Owned(Obj),
    Borrowed(&'a Obj),
}

trait Getobj<'a> {
    type Obj;

    fn obj(&self) -> Self::Obj;
}

pub struct C;

impl<'a> Getobj<'a> for C {
    type Obj = Container<'a>;

    fn obj(&self) -> Self::Obj {
        Container::Owned(Obj {
            string: "hello".to_string(),
        })
    }
}

fn main() {}
