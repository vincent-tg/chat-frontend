# Clean Architecture Structure

This project has been refactored to follow Clean Architecture principles, organizing code into distinct layers with clear separation of concerns.

## Directory Structure

```
src/
├── domain/                    # Core business logic layer
│   ├── entities.rs           # Domain entities (ChatMessage, UserInfo, RoomInfo, etc.)
│   ├── repositories.rs        # Repository trait definitions
│   └── mod.rs
│
├── application/              # Application business rules layer
│   ├── services.rs           # Application services (MessageService, UserService)
│   ├── use_cases/            # Use case implementations
│   │   ├── send_message.rs
│   │   ├── join_room.rs
│   │   ├── load_messages.rs
│   │   └── mod.rs
│   └── mod.rs
│
├── infrastructure/           # External concerns layer
│   ├── storage/              # Storage implementations
│   │   ├── message_repository.rs  # LocalStorage implementation for messages
│   │   ├── user_repository.rs      # LocalStorage implementation for users
│   │   └── mod.rs
│   ├── websocket/            # WebSocket client
│   │   ├── client.rs         # WebSocket client implementation
│   │   ├── message_types.rs  # WebSocket message types (ClientMessage, ServerMessage)
│   │   └── mod.rs
│   └── mod.rs
│
├── presentation/             # UI layer
│   ├── hooks/                # Custom hooks (placeholder for future use)
│   └── mod.rs
│
├── shared/                   # Shared utilities and configuration
│   ├── config.rs             # Application configuration constants
│   ├── utils.rs              # Utility functions (UUID generation, etc.)
│   └── mod.rs
│
├── components/               # UI components (unchanged)
│   └── ...
│
├── styles/                   # Styles (unchanged)
│   └── ...
│
└── main.rs                   # Application entry point
```

## Layer Responsibilities

### Domain Layer (`domain/`)
- **Entities**: Core business objects (ChatMessage, UserInfo, RoomInfo, UserStatus)
- **Repository Traits**: Interfaces defining data access contracts
- **No dependencies** on other layers

### Application Layer (`application/`)
- **Services**: Orchestrate domain logic and coordinate between repositories
- **Use Cases**: Specific application workflows (SendMessage, JoinRoom, LoadMessages)
- **Depends on**: Domain layer only

### Infrastructure Layer (`infrastructure/`)
- **Repository Implementations**: Concrete implementations of domain repository traits
  - `LocalStorageMessageRepository`: Stores messages in browser localStorage
  - `LocalStorageUserRepository`: Stores user ID in browser localStorage
- **WebSocket Client**: Handles WebSocket communication
- **Message Types**: WebSocket protocol message definitions
- **Depends on**: Domain layer (implements repository traits)

### Presentation Layer (`presentation/`)
- **Pages**: Page-level components (currently App is in main.rs)
- **Hooks**: Custom React-like hooks for state management
- **Depends on**: Application and Infrastructure layers

### Shared Layer (`shared/`)
- **Config**: Application-wide configuration constants
- **Utils**: Reusable utility functions
- **No dependencies** on other layers

## Key Benefits

1. **Separation of Concerns**: Each layer has a clear, single responsibility
2. **Testability**: Domain logic can be tested independently of infrastructure
3. **Flexibility**: Easy to swap implementations (e.g., different storage backends)
4. **Maintainability**: Clear structure makes it easier to find and modify code
5. **Scalability**: Easy to add new features following the established patterns

## Migration Notes

- Old files (`types.rs`, `storage.rs`, `websocket.rs`) have been removed
- Components now import from `domain::entities` instead of `types`
- Main application uses services from the application layer
- Repository implementations are injected via trait objects for flexibility

## Future Improvements

- Extract App component to `presentation/pages/app.rs`
- Add more use cases as needed
- Consider adding a dependency injection container
- Add unit tests for domain and application layers
- Consider adding error handling types in the domain layer
