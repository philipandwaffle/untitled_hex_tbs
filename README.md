# About The Project
This is an currently untitled hex turn based strategy game. Trying to learn a bit about server/client archictecture and how state is validated and synced accross multiple clients.

# Features
* Client that can connect to a lobby with other clients
* Server that manages game state and validation of client input when making turns
* A custom implementation of a cubic hexagonal coordinate system based of the great guide by redblobgames https://www.redblobgames.com/grids/hexagons/
* A* path finding
* Recursive flood fill

# Getting started
Clone this repo

## Launching the server/client
In the root dir run `cargo r --bin server` to start the server 
In the root dir run `cargo r --bin client` to launch a client instance 

## Connecting a client to the server
I have 2 client instances. To join a locally running server press multiplayer and press the connect button while the server is running. After you've joined the server press the "Start Game" button on the server window
<img width="2552" height="1386" alt="image" src="https://github.com/user-attachments/assets/9c6f74ea-1240-42b5-800e-7c7da8f57dca" />

At this point you will be put into a game where you can control both client characters using GUI
<img width="2556" height="1385" alt="image" src="https://github.com/user-attachments/assets/e8f34d8d-3925-4dee-bb16-945ec48f9e2d" />
