### URL
- The system should accept multiple URL formats, the same as yt-dlp library, but mainly youtube links.
- The user should paste their URL automatically or click on a button that pastes it, also browsers should have a deep linking version of this to download from the media's site directly.
- If the URL is invalid the system should show an error message directly in the URL text input as sub-text/sub-label

### Formats and Metadata
- The downloaded media should include --embed-metadata flag that comes from yt-dlp library, pritoritizing thumbnails, embed subs and langs e.g. --embed-metadata --embed-thumbnail --embed-subs --sub-langs flags
- For audio only, the system should accept the audio format, the embed thumbnail and  flags as these ones: --parse-metadata "title:%(artist)s - %(title)s" --embed-metadata "URL"
- The system should have an extra settings button to check the available metadata and manipulate them before to download (or already downloaded files if the first option is not possible) here, the user should be able to set their own metadata for the video/audio file.
- For extra formats as Flac or wmv or the ones not supported natively by yt-dlp, the system should use ffmpeg library.
- the metadata manipulation for ffmpeg downloaded files should be handled as well.

### Error cases
- Private or deleted videos should show a toast message saying that the video was unavailable
- The download process can be canceled in any moment, showing an info message that it was canceled by the user.
- The system should show an network connection error in the same place where the video should be previsualized when the user lost the internet, also, in the same exception window it should show a reload/try again button


### Extras
- The system should allow sequential videos (playlists) as yt-dlp does, this would be also cancellable by the user.
- Before a sequential download start, the system should notify to the user that this will download multiple videos, also the user should confirm before start, or having the option of only download the video from the url ignoring the playlist (this should use an URL sanitizer class)
- The system shouldn't allow multiple downloads at the same time (for security, some sites may block our connection)
- We should store the files after the user clicks on download only.