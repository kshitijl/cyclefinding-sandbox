/*

*/

#[derive(Debug)]
struct CycleResult {
    lam: usize,
    mu: usize,
}

fn partial_floyd<T, FS>(start: T, successor: &FS) -> CycleResult
where
    T: Clone + PartialEq,
    FS: Fn(T) -> T,
{
    let mut tortoise = successor(start.clone());
    // do other stuff
    //

    CycleResult { lam: 10, mu: 20 }
}
fn partial_brent<T, FS>(start: T, successor: &FS) -> CycleResult
where
    T: Clone + PartialEq,
    FS: Fn(T) -> T,
{
    let mut tortoise = successor(start.clone());
    // do other stuff
    //

    CycleResult { lam: 10, mu: 19 }
}

fn minimal_mu<T, FS, FC>(start: T, successor: &FS, alg: FC) -> CycleResult
where
    T: Clone + PartialEq,
    FS: Fn(T) -> T,
    FC: Fn(T, &FS) -> CycleResult,
{
    let original_answer = alg(start.clone(), &successor);

    let hare = successor(start.clone());
    let turlte = successor(hare);
    CycleResult {
        lam: original_answer.lam + original_answer.mu,
        mu: original_answer.mu - 1,
    }
}

// fn partial_floyd(start, successor) -> { lam, mu }
// fn partial_brent(start

// fn minimal_mu( ... ) -> { lam, mu } // minimal mu

// want floyd and brent to NOT repeat code inside `minimal_mu`
// fn floyd(start, successor) -> { lam, mu } // this mu should be minimal
// fn brent(start, successor) -> { lam, mu } // this mu should be minimal

fn main() {
    let answer = minimal_mu(0, &|n| (n + 1) % 5, partial_floyd);
    println!("{:?}", answer);
    let answer = minimal_mu(0, &|n| (n + 1) % 5, partial_brent);
    println!("{:?}", answer);
}
