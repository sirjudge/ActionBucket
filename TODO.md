## System state changer enhancement
- I'm still thinking this is the way to go long term for handling more complex scene transitions but is also come in handy a couple of times to help separate one thing to the other. 
- Probably a better way to only run the interface spawn/despawn methods when the state is changed rather than on tick update or set it to only change once. if only change once maybe keep a component specific bool flag or perhaps bit mask type flags for keeping track of things.

## New Custom Errors 
- Research how to write my own internal error with just an error string property 
- I am currently returning a human readable string
- Edit: I think a good comp
