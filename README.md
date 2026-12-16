# worlde-solver
rust... need i say more?
o


# how to use
s0 a0 l1 e1 t0
Word { score: 62, word: "fleck" }
f0 l1 e1 c0 k0
Word { score: 62, word: "bugle" }
b0 u0 g0 l2 e1
Word { score: 55, word: "reply" }

your letter followed by 0 for gray 1 yellow and 2 green
then just keep going
W 

--- 

IF YOURE EVER CONFUSED ABOUT LIFETIMES 

here is my intuition (genuinely took me 2 years to get ts)

mostly for me but if it helps soemone else thats cool

Let's take the following code:
```rust
struct Borrower <'a>{
  reference: &'a String
}
```

This, in its most possible explicit form can be written as the following

```rust
struct Borrower <'s: 'a>{
  reference: &'a String
}
```

This isn't valid rust, but it helps to illustrate a hidden parameter. Inituively, the syntax 's:'a says the following: The lifetime of 's must outlive or at least be as long as the lifetime of 'a. In this context, the lifetime of 's is the lifetime of the object that you are borrowing from. So the object you borrow from, must live as long as the reference that you hold from it.
 
let's say 's is the lifetime of an incoming reference. To better illustrate this, let's view the following annotated example

```
let b; //let's say this has lifetime of 'a
{
  let s = String::from("hello"); // this has lifetime 's
  b = Borrower{reference: &s};
} // 's ends here
println!("{}", b.reference); //compiler error
```


when b borrows its reference from s, we say in code that the incoming lifetime reference ('s), must exceed the lifetime of the reference that b borrows. Here, this is not the case. b has a lifetime that extends past the lifetime of the thing it borrows from. 

Essentially, a struct will hold reference with a specific lifetime of 'a. that is what you declare in the syntax. Implicitly, when you now hold a reference, any incoming reference must be greater than that generated reference of 'a.


btw, it's implied throughout that we're not dealing with non-lexical lifetimes. This essentially means that you can have a reference to something that doesn't exist as long as you don't USE it. this is just to not complicate the explanation

see the following
```rust

let b;
{
    let s = String::from("hello");
    b = Borrower { reference: &s };
    println!("{}", b.reference);
}
//b is TECHNICALLY valid here, but if you use it, you get shouted at by the compiler
//b is still in scope, but the borrow is no longer active. if you referenced other things in b, then that would still work, the lifetime parameter only tied to 'a.
```


original paragraph

---
so the intuition behind the syntax is the following. The Borrower class or struct will generate references with lifetime of 'a. Any incoming reference (implied) must outlive this reference. if it does, then all is good, because there are no dangling references. if it doesn't, then the refernece is invalid, and must be caught.


---

the problem with my original understanding is that the syntax of <'a> doesn't immediately  or explicitly imply that there is an external lifetime at play that needs to be taken into account
```
