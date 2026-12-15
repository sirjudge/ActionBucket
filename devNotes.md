## **11/21/2026 8:45:00 pm EST**
started initial design of how lobby and player architecture should go. This is the first iteration of this design and serves as a historic point of a larger design, Yippee!

I think this diagram should be completed BEFORE I continue with the in game and lobby plugin development. Once this document's v1 draft goes to v1 final the current code should be re-evaluated for correctness to this diagram. The current implementation

## 11/22/2026 9:33:27 am EST
I've finished the V1 architecture diagram to cover most of the interactions I expect in the game. The player input local vs remote is still rocky and should be considered "experimental" while I keep thinking about the best way to do it.

At this point I've decided to separate the in match plugin and the player input plugins since they do two different tasks. The player input plugin will keep track of the local players (up to 8 local players supported) and will keep track of the player and their respective controller/keyboard device ID. This plugin will additionally be responsible for syncing the remote players (either lobby host or other remote players, doesn't matter in this case).

When player input is received either locally or remote, both inputs will be matched to the correct fighter in the match and the input event either passed along to the in game plugin or handled specifically within the player input plugin. This part is still up in the air as implementation difficulty and MVP iteration will help determine how this exactly plays out.

## 11/24/2026 2:12:43 pm EST
Today's task was finishing the implementation of adding and disconnecting a player from a lobby based on a player connection message firing.

Still a bit up in the air about how to best go about handling player vs CPU but moved that decision out of Fighter and onto Player struct for now.

Additionally, worked on getting unit tests started for game_lobby and player as well as starting to increase test coverage on the fighter struct.

## 11/30/2026 6:59:20 pm EST
Finished the refactored logic for separating the game lobby and the game client + updated the game player/fighter spawning. Although remote joining isn't implemented yet this marks a pretty huge milestone for supporting locally joined players.

There's still work to be done in order to distinguish different local players within the local game client to handle input differently but the base logic being complete will make this a lot easier to implement now.

Additionally started cooking up some additional sprites and thinking about how the various fighter moves should be implemented. This is probably a good excuse to take a walk down Rust traits and Rust inheritance to have a set of methods that the fighter classes can implement to have their own unique versions of moves like "down b" or "side b" and so on.

Exciting work to be done!

## 12/7/2026 03:39:40 pm EST
I find myself in a constant state of renaming things but I'm content in where I've currently landed. I've renamed a bunch of stuff now that I've got a better grasp at the basic bevy stuff as well as a more "official" server and client split. 

All of this is in preparation for handling user input and syncing to and from the server. I found a crate that someone else wrote that looks like it might be pretty cool to see and perhaps maybe also has roll back support; a project called [lightyear](https://github.com/cBournhonesque/lightyear).

The current task at hand is to take user input (keyboard/mouse, gamepad, different gamepad, and so forth) and translate it to a player mapping. Probably something like controller handler > input handler > port/Player mapping > game do thing.

# 12/15/2026 03:29:2026
I've just finished getting the base level infrastructure for reading controller inputs and translating them to a pointer so each local controller can independently control the menu.

Next steps involve a lot of testing on character input design for moves and pointers
