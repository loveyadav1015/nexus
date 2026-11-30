# Nexus — STYLE.md
# Graphite & Signal Design System

---

## 1. DESIGN OVERVIEW

Nexus uses the **Graphite & Signal** design system: neutral charcoal-ink surfaces in dark mode and architectural paper/stone surfaces in light mode, paired with a crisp Signal Teal accent (`#14b8a6` dark / `#0f766e` light). The aesthetic is calm, high-legibility, and low-fatigue for long-session team communication.

**Personality:** Precision-editorial. Calm. High-contrast without harshness.
**Audience:** Technical and product teams who want fast, focused real-time collaboration.
**Signature element:** The 3-column architectural split (256px sidebar rail + flex-1 chat stream + 336px contextual thread/details panel) separated by 1px hairline borders, plus a split-pane editorial auth experience.

---

## 2. COLOR SYSTEM

All colors are defined as CSS custom properties in `frontend/src/index.css` (`:root` for light mode, `.dark` for dark mode) and mapped to semantic Tailwind utilities in `frontend/tailwind.config.js`. Components must use semantic tokens rather than hard-coded hex values.

### Dark Mode (`.dark`, default)
```
--bg-canvas:        #141416   Main chat stream & page background
--bg-sidebar:       #0e0e10   Recessed sidebar rail
--bg-surface:       #1c1c1f   Cards, modals, popovers, message hover dock
--bg-surface-hover: #242428   Hover state on list items & buttons
--bg-input:         #18181b   Text inputs & message composer
--border-subtle:    #27272c   Panel & header hairline dividers
--border-strong:    #38383f   Input borders, modal borders, active outlines
--text-primary:     #f4f4f5   Headings, usernames, primary message body
--text-secondary:   #d4d4d8   Secondary labels, channel names
--text-muted:       #a1a1aa   Subtitles, descriptions, helper text
--text-faint:       #71717a   Timestamps, disabled states, placeholders
--accent:           #14b8a6   Signal Teal — primary CTAs, active indicators, links
--accent-hover:     #2dd4bf   Hover state for primary accent
--accent-faint:     rgba(20,184,166,0.12)   Active nav tint, own-reaction bg
--accent-border:    rgba(20,184,166,0.35)   Active borders, own-reaction border
--status-online:    #22c55e
--status-away:      #eab308
--status-offline:   #71717a
--badge-bg:         rgba(20,184,166,0.16)
--badge-text:       #2dd4bf
--badge-border:     rgba(20,184,166,0.35)
--error:            #ef4444
```

### Light Mode (`:root`)
```
--bg-canvas:        #fafafa
--bg-sidebar:       #f2f2f4
--bg-surface:       #ffffff
--bg-surface-hover: #eaecef
--bg-input:         #ffffff
--border-subtle:    #e4e4e7
--border-strong:    #d4d4d8
--text-primary:     #18181b
--text-secondary:   #3f3f46
--text-muted:       #52525b
--text-faint:       #71717a
--accent:           #0f766e
--accent-hover:     #0d9488
--accent-faint:     #f0fdfa
--accent-border:    #99f6e4
--status-online:    #16a34a
--status-away:      #ca8a04
--status-offline:   #71717a
--badge-bg:         #ccfbf1
--badge-text:       #0f766e
--badge-border:     #5eead4
--error:            #dc2626
```

---

## 3. TYPOGRAPHY

### Font Family
```
Primary (sans): 'Plus Jakarta Sans', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif
Mono (mono):    'JetBrains Mono', 'SF Mono', 'Fira Code', monospace
```

### Type Scale & Usage
```
text-[11px]   Timestamps (font-mono tabular-nums), @handles, unread counters
text-xs       12px — Section headers (sentence case), descriptions, reaction counts, helper text
text-sm       14px — Message body (leading-relaxed), sidebar items, input text
text-base     16px — Modal titles, panel headers
text-lg       18px — DM details username, auth subheadings
text-xl/2xl   20–24px — Auth headlines & workspace branding
```

### Font Weights & Treatments
```
font-normal    400 — Message content, body text
font-medium    500 — Sidebar items, labels, form controls
font-semibold  600 — Usernames, channel header, modal titles, primary buttons
font-bold      700 — Auth display titles
```
- Use **sentence case** for sidebar section headers (`Channels`, `Direct messages`) rather than tracked-out all-caps labels.
- Use `font-mono tabular-nums` for timestamps and unread counts so columns align cleanly.

---

## 4. SPACING, RADII & LAYOUT

```
Sidebar width:          256px (w-sidebar)
Thread panel width:     336px (w-panel)
DM details panel width: 296px (w-dm-details)
Header height:          52px (h-header)
Border radii:           sm (4px) badges/tags · md (6px) buttons/nav items · lg (10px) inputs/composer · xl (14px) modals
```

---

## 5. TAILWIND CONFIG (`frontend/tailwind.config.js`)

Semantic tokens are mapped directly in `theme.extend`:
- `colors`: `canvas`, `sidebar`, `surface`, `surface-hover`, `input`, `border-subtle`, `border-strong`, `ink-primary`, `ink-secondary`, `ink-muted`, `ink-faint`, `accent`, `accent-hover`, `accent-faint`, `accent-border`, `status-online`, `status-away`, `status-offline`, `badge-bg`, `badge-text`, `badge-border`, `danger`
- `fontFamily`: `sans` (`Plus Jakarta Sans`), `mono` (`JetBrains Mono`)
- `borderRadius`: `sm`, `md`, `lg`, `xl`
- `width`: `sidebar`, `panel`, `dm-details`
- `height`: `header`

---

## 6. LAYOUT ARCHITECTURE

```
FULL APP LAYOUT (3 columns, full screen, no page scroll):

┌─────────────────────────────────────────────────────────────┐
│ SIDEBAR (256px fixed)  │ CHAT AREA (flex-1) │ PANEL (336px) │
│                        │                    │ Thread OR     │
│ [Workspace Header]     │ [Chat Header h-13] │ DM Details    │
│ [Channels]             │ [Message List]     │ (conditional) │
│ [Direct messages]      │ [flex-1 scroll]    │               │
│ [User Bar]             │ [Typing Indicator] │               │
│                        │ [Message Input]    │               │
└─────────────────────────────────────────────────────────────┘
```

Responsive behavior:
- Below `md` (768px): Sidebar slides in as an overlay drawer with backdrop; Thread/DM panels take full width or overlay cleanly without horizontal overflow.
- Auth pages (`Login`, `Register`): Split-pane layout on `lg+` (workspace identity panel left, form right); centered single-column card on smaller screens.

---

## 7. MICRO-INTERACTIONS & ACCESSIBILITY

- Hover transitions: `transition-colors duration-150`
- Accessible focus: `:focus-visible` `2px solid var(--accent)` outline
- Reduced motion: `@media (prefers-reduced-motion: reduce)` disables animations/transitions
- All interactive controls must have accessible `aria-label` or visible text and meet WCAG AA contrast in both light and dark modes.

---

## 10. COMPLETE AGENT PROMPT — BUILD FULL FRONTEND

```
You are building the complete frontend for "Nexus".
The backend is running at http://localhost:5000 with these confirmed
working endpoints and socket events (Phase 2 is complete and verified).

Read STYLE.md (this file) before writing a single line of code.
Every color, spacing, font size, and component shape must match the
design system defined above EXACTLY. No deviations.

══════════════════════════════════════════════════════════════════
CONFIRMED BACKEND CONTRACT
══════════════════════════════════════════════════════════════════

Database tables (SERIAL integer PKs):
  users: id, username, email, password_hash, avatar_url, status,
         bio, display_name, created_at
  channels: id, name, description, created_by, created_at
  channel_members: channel_id, user_id, joined_at
  messages: id, channel_id, user_id, parent_id, content,
            is_edited, is_deleted, created_at, updated_at
  reactions: id, message_id, user_id, emoji, created_at
  dm_conversations: id, user1_id, user2_id, created_at
  dm_messages: id, dm_conversation_id, sender_id, content,
               is_deleted, created_at
  channel_reads: channel_id, user_id, last_read_at
  notifications: id, user_id, type, message_id, is_read, created_at

REST API (all protected with Bearer token except auth):
  POST   /api/auth/register      body: {username,email,password}
                                 res:  {user, token}
  POST   /api/auth/login         body: {email,password}
                                 res:  {user, token}
  GET    /api/auth/me            res:  {user}
  GET    /api/channels           res:  {channels} (with unread_count)
  POST   /api/channels           body: {name,description}
                                 res:  {channel}
  GET    /api/channels/:id/messages?limit=50&offset=0
                                 res:  {messages}
  POST   /api/channels/:id/read  res:  {success:true}
  POST   /api/messages           body: {channel_id,content,parent_id}
                                 res:  {message}
  PUT    /api/messages/:id       body: {content}
                                 res:  {message}
  DELETE /api/messages/:id       res:  {success:true}
  GET    /api/messages/:id/replies res: {replies}
  POST   /api/reactions          body: {message_id,emoji}
                                 res:  {reaction}
  DELETE /api/reactions          body: {message_id,emoji}
                                 res:  {success:true}
  GET    /api/users              res:  {users}
  GET    /api/users/:id          res:  {user}
  PUT    /api/users/:id          body: {display_name,bio,avatar_url}
                                 res:  {user}
  PATCH  /api/users/:id/status   body: {status}
                                 res:  {user}
  GET    /api/dms/conversation/:userId  res: {conversation}
  GET    /api/dms/:id/messages   res:  {messages}
  POST   /api/dms                body: {conversation_id,content,receiver_id}
                                 res:  {message}
  GET    /api/search?q=&channel_id=  res: {results}

Socket.io events:
  Client → Server:
    join_channel    { channelId }
    leave_channel   { channelId }
    typing_start    { channelId }
    typing_stop     { channelId }
    mark_read       { channelId }

  Server → Client:
    new_message          full message object with user joined
    message_deleted      { messageId, channelId }
    message_edited       full updated message object
    reaction_added       { messageId, channelId, userId, emoji, id }
    reaction_removed     { messageId, channelId, userId, emoji }
    user_status_change   { userId, status }
    user_typing          { userId, username, channelId }
    user_stop_typing     { channelId }
    new_dm               { conversationId, message }
    user_joined_channel  { userId, username, channelId }

Token: JWT stored in localStorage key 'token'
User:  JSON stored in localStorage key 'user'
Socket auth: io('/', { auth: { token } })

══════════════════════════════════════════════════════════════════
SCAFFOLD COMMANDS — run in order
══════════════════════════════════════════════════════════════════

cd rapid-relay
npm create vite@latest frontend -- --template react
cd frontend
npm install
npm install axios socket.io-client zustand react-router-dom
npm install lucide-react date-fns react-hot-toast emoji-picker-react
npm install -D tailwindcss postcss autoprefixer
npx tailwindcss init -p

══════════════════════════════════════════════════════════════════
FILE LIST — create every file below, complete, no TODOs
══════════════════════════════════════════════════════════════════

CONFIG FILES:
  frontend/tailwind.config.js      → full config from STYLE.md section 8
  frontend/src/index.css           → full CSS from STYLE.md section 9
  frontend/vite.config.js          → proxy /api and /socket.io to :5000
  frontend/.env                    → VITE_API_URL=http://localhost:5000

API LAYER:
  frontend/src/api/axios.js
    - baseURL: '/api'
    - request interceptor: attach Bearer token from localStorage
    - response interceptor: 401 → clear storage → redirect /login

  frontend/src/api/auth.js
    - login(email, password)     → POST /auth/login
    - register(user,email,pass)  → POST /auth/register
    - getMe()                    → GET /auth/me

  frontend/src/api/channels.js
    - getChannels()
    - createChannel(name, desc)
    - getChannelMessages(id, offset=0)
    - markChannelRead(id)

  frontend/src/api/messages.js
    - sendMessage(channel_id, content, parent_id=null)
    - editMessage(id, content)
    - deleteMessage(id)
    - getReplies(id)

  frontend/src/api/reactions.js
    - addReaction(message_id, emoji)
    - removeReaction(message_id, emoji)

  frontend/src/api/users.js
    - getAllUsers()
    - getUserById(id)
    - updateUser(id, fields)
    - updateStatus(id, status)

  frontend/src/api/dms.js
    - getOrCreateConversation(userId)
    - getDMMessages(conversationId)
    - sendDMMessage(conversation_id, content, receiver_id)

  frontend/src/api/search.js
    - searchMessages(q, channel_id=null)

SOCKET SERVICE:
  frontend/src/services/socket.js
    - connectSocket(token): creates io('/', {auth:{token},
        transports:['websocket'], reconnection:true})
    - disconnectSocket()
    - getSocket(): returns socket instance

ZUSTAND STORES:
  frontend/src/store/authStore.js
    State: user, token, isAuthenticated
    Hydrate from localStorage on init
    Actions: setAuth(user,token), logout(), updateUser(u)

  frontend/src/store/channelStore.js
    State: channels[], activeChannelId, unreadCounts{}
    Actions: setChannels, setActiveChannel, addChannel,
             incrementUnread, clearUnread

  frontend/src/store/messageStore.js
    State: messages{}, threads{}, activeThread
    Actions: setMessages, addMessage, deleteMessage,
             editMessage, addReaction, removeReaction,
             setThreadMessages, addThreadMessage,
             setActiveThread, clearActiveThread

  frontend/src/store/userStore.js
    State: users[], onlineUsers{}
    Actions: setUsers, updateUserStatus

  frontend/src/store/dmStore.js
    State: conversations[], activeConversation, dmMessages{}
    Actions: setConversations, setActiveConversation,
             setDMMessages, addDMMessage

CUSTOM HOOKS:
  frontend/src/hooks/useSocket.js
    Register ALL socket event listeners.
    Return { typingUsers }
    Handle: new_message, message_deleted, message_edited,
            reaction_added, reaction_removed, user_status_change,
            new_dm, user_typing, user_stop_typing

  frontend/src/hooks/useMessages.js
    Fetch messages for channelId on change.
    Return { messages, loading }

  frontend/src/hooks/useAuth.js
    loginUser, registerUser, logoutUser
    Connect/disconnect socket on auth change.

PAGES:
  frontend/src/pages/Login.jsx
    Design: STYLE.md section 5.1
    - Centered card on full dark screen
    - Logo icon + "Nexus" text
    - Email input, Password input with Eye/EyeOff toggle
    - Error message in #e8502a
    - "Log In" button full width
    - Link to /register
    - No <form> tags — use div + onClick

  frontend/src/pages/Register.jsx
    Design: STYLE.md section 5.2
    - Top navbar with logo
    - Centered card
    - Username (User icon), Email (Mail icon),
      Password (Lock icon + Eye toggle) inputs
    - "Create Account" button
    - Link to /login
    - Footer copyright line
    - No <form> tags

  frontend/src/pages/Workspace.jsx
    Protected route — redirect to /login if !isAuthenticated
    Layout: flex row, h-screen, overflow-hidden
    On mount: connectSocket, fetchChannels, fetchUsers
    Call useSocket() here to register all listeners
    Render: <Sidebar /> + <ChatArea /> or <DMArea />
            + optional thread/details panel

  frontend/src/pages/NotFound.jsx
    Centered 404 message, link back to /

SIDEBAR COMPONENTS:
  frontend/src/components/sidebar/Sidebar.jsx
    Design: STYLE.md section 5.3
    Full sidebar with workspace header, channels section,
    DMs section, user bar at bottom.

  frontend/src/components/sidebar/ChannelList.jsx
    Design: STYLE.md section 5.3 channel items
    Map channels, show active state, unread badges.
    On click: setActiveChannel, join_channel socket,
              clearUnread, markChannelRead, clearActiveThread

  frontend/src/components/sidebar/DMList.jsx
    Design: STYLE.md section 5.3 DM items
    List users (exclude self), status dots, on click open DM.

  frontend/src/components/sidebar/CreateChannelModal.jsx
    Design: STYLE.md section 5.9
    Hash-prefixed input, description textarea,
    Cancel/Create buttons. On create: API call → addChannel
    → setActiveChannel → close.

  frontend/src/components/sidebar/UserPickerModal.jsx
    Modal listing all users except self.
    Search filter input.
    Click → getOrCreateConversation → setActiveConversation
    → setActiveChannel(null) → close.

CHAT COMPONENTS:
  frontend/src/components/chat/ChatArea.jsx
    Design: STYLE.md section 6
    flex row: chat column (flex-1) + ThreadPanel (if activeThread)
    ChatHeader + MessageList + TypingIndicator + MessageInput

  frontend/src/components/chat/ChatHeader.jsx
    Design: STYLE.md section 5.4
    Channel name, description, right-side icon buttons.
    Search icon toggles SearchBar overlay.

  frontend/src/components/chat/MessageList.jsx
    Design: STYLE.md section 5.5
    Auto-scroll to bottom on new messages.
    Date dividers between groups.
    Loading skeleton (5 gray bars).
    Empty state text.
    "Load earlier messages" button at top (pagination).
    Render MessageItem for each message.

  frontend/src/components/chat/MessageItem.jsx
    Design: STYLE.md section 5.5
    - message-group class for hover toolbar visibility
    - Avatar + username + timestamp + content
    - (edited) label
    - Deleted state
    - Hover toolbar: react, reply, edit (own), delete (own)
    - Inline edit mode (textarea + save/cancel)
    - ReactionBar below content

  frontend/src/components/chat/ReactionBar.jsx
    Design: STYLE.md section 5.5 reaction pills
    Group by emoji, show count, highlight own reactions.
    Click to toggle add/remove reaction.
    Optimistic UI update before API call.

  frontend/src/components/chat/MessageInput.jsx
    Design: STYLE.md section 5.6
    - Input box with textarea + bottom toolbar INSIDE the box
    - Emoji picker (emoji-picker-react) toggled by Smile icon
    - Enter to send, Shift+Enter for newline
    - Typing events: emit typing_start on first keystroke,
      debounce 1500ms for typing_stop
    - Send button disabled when content empty

  frontend/src/components/chat/ThreadPanel.jsx
    Design: STYLE.md section 5.7
    - w-80 right panel, border-l
    - Parent message condensed at top
    - "N replies" divider
    - Scrollable reply list
    - MessageInput at bottom with parent_id

  frontend/src/components/chat/TypingIndicator.jsx
    Design: STYLE.md section 7 (bouncing dots)
    Show "[username] is typing..." with 3 animated dots.
    Read from useSocket typingUsers[channelId].

  frontend/src/components/chat/WelcomeScreen.jsx
    Centered empty state when no channel or DM selected.

DM COMPONENTS:
  frontend/src/components/dm/DMArea.jsx
    Same layout as ChatArea but for DMs.
    Header shows other user's name + status dot + Info icon.
    Info icon toggles DMDetailsPanel.
    On mount: fetch getDMMessages.
    Listen to new_dm socket event.

  frontend/src/components/dm/DMDetailsPanel.jsx
    Design: STYLE.md section 5.8
    - User avatar (lg) + display_name + status + bio
    - Info rows: username, member since
    - Shared files section (3 placeholder file items)
      with FileText icons in red bg

SEARCH:
  frontend/src/components/ui/SearchBar.jsx
    Design: STYLE.md section 5.10
    - Dropdown overlay from chat header
    - Debounced 400ms search
    - Results: channel badge + sender + timestamp + content
    - Keyword highlighting with highlightMatch() function:
        Split text by query (RegExp case-insensitive)
        Wrap matches in <mark> with accent bg styling
    - Click result: setActiveChannel(result.channel_id), close

UI PRIMITIVES:
  frontend/src/components/ui/UserAvatar.jsx
    Design: STYLE.md section 5.11
    Props: user, size(sm/md/lg), showStatus(bool)
    Image or initials fallback. Status dot overlay.

  frontend/src/components/ui/Modal.jsx
    Overlay + centered box. Close on Escape + overlay click.
    Props: isOpen, onClose, title, children

  frontend/src/components/profile/UserProfileModal.jsx
    Inside Modal. Fields: avatar_url, display_name, bio, status.
    Live avatar preview. Save → updateUser + updateStatus APIs.
    Success toast on save.

APP ENTRY:
  frontend/src/App.jsx
    BrowserRouter + Routes:
      /login    → Login
      /register → Register
      /         → ProtectedRoute → Workspace
      *         → NotFound
    ProtectedRoute: checks isAuthenticated, redirects to /login
    <Toaster position="top-right" /> from react-hot-toast

  frontend/src/main.jsx
    Standard Vite React entry point.

══════════════════════════════════════════════════════════════════
STRICT RULES — never violate these
══════════════════════════════════════════════════════════════════

COLORS:
  Never use white backgrounds anywhere in the app.
  Never use Tailwind's default blue (blue-500/blue-600).
  Always use exact hex values from STYLE.md section 2.
  Use bg-[#hex] syntax for custom colors not in tailwind config.

LAYOUT:
  Never allow page-level scroll — all scroll happens inside
  message lists only.
  Three-column layout must be visible simultaneously when
  thread or DM details panel is open.
  Sidebar always 260px, never collapses on desktop.

FORMS:
  Never use HTML <form> tags — use div + onClick handlers.
  Never use localStorage for anything except 'token' and 'user'.

STATE:
  Never use React Context for global state — Zustand only.
  Never use class components — functional + hooks only.
  Never use Redux.

SOCKETS:
  Always check socket exists before emitting:
    const socket = getSocket()
    if (socket) socket.emit(...)
  Always clean up socket listeners in useEffect return.

API:
  All API calls inside try/catch blocks.
  Never return or display password_hash.
  Always parse URL param IDs with parseInt() before SQL use.

FEEDBACK:
  All success and error feedback via react-hot-toast only.
  No browser alert() or confirm() — use inline UI instead.
  Confirm before delete: inline "Are you sure?" UI, not browser dialog.

ACCESSIBILITY:
  All icon-only buttons must have title or aria-label attribute.
  Inputs must have associated labels.

══════════════════════════════════════════════════════════════════
10-STEP VERIFICATION CHECKLIST
══════════════════════════════════════════════════════════════════

After npm run dev, manually verify:

1. http://localhost:5173 redirects to /login
   Login page matches STYLE.md 5.1 exactly:
   ✓ Dark centered card, logo, fields, eye toggle, error state

2. Register page matches STYLE.md 5.2:
   ✓ Navbar, icon-prefixed inputs, footer copyright

3. Register new user → redirects to workspace:
   ✓ Sidebar shows 4 channels, DM list shows other users

4. Click #general:
   ✓ Channel highlighted bg-[#1164a3]
   ✓ Messages load with avatars, timestamps, display_name
   ✓ Date dividers appear

5. Type message + Enter:
   ✓ Appears instantly (no refresh)
   ✓ Open second browser as alice → message appears live

6. Hover message:
   ✓ Toolbar appears (react/reply/edit/delete)
   ✓ Click emoji → picker opens → reaction pill appears
   ✓ Second browser sees reaction live

7. Click Reply on a message:
   ✓ Thread panel opens (3-column layout)
   ✓ Parent message shown at top
   ✓ Type reply → appears in thread

8. Click user in DM section:
   ✓ DM area opens, send message works
   ✓ Click Info icon → Details panel slides in
   ✓ Shows avatar, name, bio, shared files section

9. Create channel modal:
   ✓ # prefix on name input
   ✓ Channel appears in sidebar after creation

10. Search:
    ✓ Search bar opens from header icon
    ✓ Results show channel badge + keyword highlighted
    ✓ Click result navigates to that channel

══════════════════════════════════════════════════════════════════
START COMMAND
══════════════════════════════════════════════════════════════════

cd rapid-relay/frontend && npm run dev
# App at http://localhost:5173
# Backend must be running at http://localhost:5000
```

---

*End of STYLE.md*
*Version: 1.0 | Project: Nexus*
*This file is the single source of truth for all frontend design decisions.*