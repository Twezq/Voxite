This is the ideas document! I'll put everything here for the features I want for Voxite.

Context:
This app is supposed to be the ultimate rival to Discord. Although that is a very high bar to overcome, I think that it is possible.
The name Voxite comes from the Latin word Vox, which means "voice" in English. After I saw the definition of "vox", I stuck "ite" on the end, and it turned into Voxite! (Cool fun fact!) Bonus: "-ite" is the ending for minerals and crystals (like quartzite), so Voxite basically sounds like a gem made of voice.
Voxite is not meant to be a "Corporate Company". I started this project because I want to provide something better than Discord for users, because they deserve an honest service.

Privacy promise:
Voxite only stores what it actually needs to work, and nothing more. Some things HAVE to be stored on the servers for the app to function, like:
  - Chat history (so your messages are still there when you come back)
  - Servers you own or joined
  - Your settings
  - Your IP address while connected (every app sees this, it's how the internet works)
What Voxite will NEVER do:
  - Ask for private info it doesn't need, like your age or phone number (phone number only if YOU choose to use it for 2FA)
  - Sell your data to anyone
  - Use your messages, voice or anything else to train AI
  - Track you for ads
(Note to self: some countries legally require age checks for certain apps. Double check the laws before promising "never ask age" publicly. Only promise what I can actually keep!)
Future goal: end-to-end encryption for DMs, so only the people in the conversation can read them. Not even the Voxite servers.

Ideas List:

0. MOST IMPORTANT - Accessibility. This means two things:
  - Runs everywhere: any User on any device (Windows, Mac, Linux, Android, iOS, web) should be able to run Voxite normally, with no issues whatsoever. I'll start with one platform first and expand from there.
  - Usable by everyone: people with disabilities should be able to use Voxite just as easily. Screen reader support, colorblind friendly themes, full keyboard control, adjustable text size, etc. Discord is pretty weak here, so this is a chance to be better.

1. Plain language TOS summary. When downloading Voxite and agreeing to the TOS, I want the User to be able to view a small page of relevant information. Unlike a normal TOS page which contains 20+ pages of junk (necessary junk), I want the most important part of the TOS to be SUPER accessible to the average User, so they know what they "hand over" when using Voxite. The summary has to always match the full TOS!

2. Very fast app. Nothing in Voxite should slow down the User's device. Everything in Voxite should feel fast, snappy and responsive. (Discord is built on Electron, which is basically a whole web browser. Voxite is native Rust, so it can be WAY lighter.)

3. App size. When you download Voxite I want the total size of the app to be SUPER low, under 50mb if it's possible. With app size I mean everything the app itself takes up (code, GUI, icons, fonts, etc).
   Stuff that gets downloaded while using Voxite (images, videos and files from chats and servers) goes into a separate cache folder. Inside Voxite there will be a storage manager where the User can:
     - See how much space Voxite is using and what is taking up that space
     - Browse the stored files
     - Clear everything at once, or select and delete individual files
   (Images and videos are already compressed, so compressing them again barely saves anything. A normal folder + a good storage manager does the job.)

4. Modes. Every behaviour in Voxite (image quality, GIFs, animations, sounds, etc) will be its own setting. A mode is just a preset that flips a bunch of those settings at once. The User picks a mode and can still tweak any setting after. Modes:
  - "Casual Mode" - the default mode on first launch. A good balance between speed and quality. (This replaces the "Optimised Mode" idea, they were basically the same thing.)
  - "Light Speed Mode" - for people who live on slow or limited internet connections. Spends as little wifi or data as possible and prioritises speed over quality. Configurable: image quality, whether GIFs autoplay, showing file sizes before loading, only loading images/videos/files when you click on them, etc.
  - "Focused Mode" - for Users that want the best and smoothest gaming experience while Voxite runs in the background. Uses as little CPU, RAM and internet as possible so everything goes to the game, BUT voice chat must still be smooth and clear. Voice quality is the one thing this mode does not sacrifice.
  - "Silent Mode" - Voxite at its most minimal. Minimal GUI, no sounds, no animations. For when you want Voxite open but out of your way.
  - "Custom Mode" - whatever the User sets up themselves. If you change settings from a preset, you're in Custom Mode, and you can save it.
  - More modes when I think about them!

5. Directional audio. When a group of Users are in a vc and are communicating for a competitive game like cs2, I want voices to come from different directions so you can tell who is talking, even when everyone talks at once. Two levels:
  - Level 1: Every person in the call gets their own spot around you (left, right, front left, etc). Works with ANY normal headphones. The User can drag people around to change their spot. Start with this one!
  - Level 2: Voices come from where the player actually is in the game. Needs integration with each game, so it's a lot harder, but super cool. (The voice app Mumble does something like this with game plugins.)
  - Bonus: if the User has head tracking equipment, turning your head turns the sound with you.

6. More stuff coming soon

What Discord does wrong:
- The constant feeling of them wanting money. Discord constantly adds features that throw a new button in your face saying "buy this" or "buy that".
- Bad reporting system that doesnt get taken seriously, like reporting a server.
- Lagging my game. When I have discord in the background, and I'm playing on a CPU heavy game, discord can actually lag it a lot. This especially happens when I have the overlay turned on which is nice, but then again, I don't want my fps to drop.
- Putting nearly every possible feature behind a paywall. Yes, I know they need money to keep the servers up, but some stuff gets pushed too far.
- Not focusing on improving the app. They constantly worry about money, while leaving features that people want, like directional audio, in the dust. I don't get it.
