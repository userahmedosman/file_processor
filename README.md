# multi-threaded file_processor
A file processor tool built using Rust
>updated logic from a single thread to 16 threaded 

A ```Vec<PuthBuf>``` collection gets chunked to four and gets 
moved to four threads each executing a ```delete(Vec<PathBug>)``` function
each delete function chunks ```Vec<PathBuf>``` to four chunks to execute an action.
## usage

in the root of the project open cli
```cargo new 'filetype' 'filepath' 'action' ```
example ```cargo new txt ./ --delete```
