# Firebase Setup Guide

This guide walks through setting up Firebase for the Streaming Platform.

## 1. Create Firebase Project

1. Go to [Firebase Console](https://console.firebase.google.com)
2. Click "Add project"
3. Enter project name: `streaming-platform` (or your preferred name)
4. Enable Google Analytics (optional)
5. Click "Create project"

## 2. Enable Authentication

1. In Firebase Console, go to **Authentication** → **Sign-in method**
2. Enable **Email/Password**:
   - Click on Email/Password
   - Toggle "Enable"
   - Save
3. Enable **Google**:
   - Click on Google
   - Toggle "Enable"
   - Enter project support email
   - Save
4. Go to **Settings** → **Authorized domains**
   - Add `localhost` for development
   - Add your production domain(s)

## 3. Configure OAuth Consent Screen (for Google Sign-In)

1. Go to [Google Cloud Console](https://console.cloud.google.com)
2. Select your Firebase project
3. Go to **APIs & Services** → **OAuth consent screen**
4. Select **External** user type
5. Fill in required fields:
   - App name: `Streaming Platform`
   - User support email: your email
   - Developer contact: your email
6. Add scopes:
   - `openid`
   - `email`
   - `profile`
7. Add test users (your email) for development
8. Save and continue

## 4. Create OAuth 2.0 Client ID

1. Go to **APIs & Services** → **Credentials**
2. Click **Create Credentials** → **OAuth client ID**
3. Application type: **Desktop application**
4. Name: `Streaming Platform Desktop`
5. Create
6. Copy **Client ID** and **Client Secret** to `.env`:
   ```env
   GOOGLE_CLIENT_ID=your_client_id.apps.googleusercontent.com
   GOOGLE_CLIENT_SECRET=your_client_secret
   ```

## 5. Get Firebase Configuration

1. In Firebase Console, go to **Project Settings** (gear icon)
2. Under **General** tab, scroll to **Your apps**
3. Click **Web app** icon (</>)
4. Register app: `Streaming Platform Web`
5. Copy config values to `.env`:
   ```env
   FIREBASE_API_KEY=your_api_key
   FIREBASE_PROJECT_ID=your_project_id
   FIREBASE_AUTH_DOMAIN=your_project.firebaseapp.com
   FIREBASE_STORAGE_BUCKET=your_project.appspot.com
   ```

## 6. Create Firestore Database

1. Go to **Firestore Database** in Firebase Console
2. Click **Create database**
3. Choose **Production mode**
4. Select location (closest to your users)
5. Click **Enable**

## 7. Set Firestore Security Rules

Go to **Firestore Database** → **Rules** and paste:

```javascript
rules_version = '2';
service cloud.firestore {
  match /databases/{database}/documents {
    // Categories collection - public read, admin write
    match /categories/{categoryId} {
      allow read: if true;
      allow write: if request.auth != null && 
        exists(/databases/$(database)/documents/users/$(request.auth.uid)) &&
        get(/databases/$(database)/documents/users/$(request.auth.uid)).data.role == 'admin';
    }
    
    // Users collection - users can read/write own data
    match /users/{userId} {
      allow read, write: if request.auth != null && request.auth.uid == userId;
      
      // Subcollections (history, my_list, playback_progress)
      match /{collection}/{docId} {
        allow read, write: if request.auth != null && request.auth.uid == userId;
      }
    }
  }
}
```

Click **Publish**.

## 8. Create Firestore Indexes

Go to **Firestore Database** → **Indexes** → **Create index** for:

1. **Categories** collection:
   - `isActive` Ascending, `isFeatured` Descending, `order` Ascending

2. **Users/{userId}/history** subcollection:
   - `updatedAt` Descending

3. **Users/{userId}/my_list** subcollection:
   - `addedAt` Descending

3. **Users/{userId}/playback_progress** subcollection:
   - `updatedAt` Descending

## 9. Enable Firebase Storage (Optional)

For user avatars and content images:

1. Go to **Storage** in Firebase Console
2. Click **Get started**
3. Choose **Production mode**
4. Set rules:
   ```javascript
   rules_version = '2';
   service firebase.storage {
     match /b/{bucket}/o {
       match /avatars/{userId}/{fileName} {
         allow read: if true;
         allow write: if request.auth != null && request.auth.uid == userId;
       }
       match /content/{category}/{fileName} {
         allow read: if true;
         allow write: if request.auth != null && 
           exists(/databases/(default)/documents/users/$(request.auth.uid)) &&
           get(/databases/(default)/documents/users/$(request.auth.uid)).data.role == 'admin';
       }
     }
   }
   ```

## 10. Test Configuration

1. Run the application:
   ```bash
   cargo run
   ```

2. Test authentication flows:
   - Register with email/password
   - Sign in with email/password
   - Sign in with Google
   - Password reset flow

3. Verify Firestore:
   - Check **Firestore Database** → **Data** for created collections
   - Verify categories can be read

## 11. Production Checklist

- [ ] Remove test users from OAuth consent screen
- [ ] Publish OAuth consent screen (verify domain if needed)
- [ ] Update authorized domains in Firebase Auth
- [ ] Set up custom domain for Firebase Hosting (optional)
- [ ] Configure backup for Firestore
- [ ] Set up monitoring and alerts
- [ ] Review and tighten security rules
- [ ] Enable App Check for additional security

## Troubleshooting

### "API key not valid" error
- Verify `FIREBASE_API_KEY` in `.env`
- Check API key restrictions in Google Cloud Console → APIs & Services → Credentials

### Google Sign-In fails
- Verify `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET`
- Check OAuth consent screen is published
- Ensure redirect URI matches: `http://localhost:8080/callback`

### Firestore permission denied
- Check security rules are published
- Verify user has correct role in `/users/{uid}` document
- Check Firebase Console → Firestore → Rules for syntax errors

### "Quota exceeded" errors
- Firebase Spark plan has limits
- Upgrade to Blaze plan for production
- Monitor usage in Firebase Console → Usage

## Local Development with Emulators

For offline development:

```bash
# Install Firebase CLI
npm install -g firebase-tools

# Login
firebase login

# Initialize emulators
firebase init emulators

# Start emulators
firebase emulators:start
```

Update `.env` for emulator:
```env
FIREBASE_API_KEY=demo-api-key
FIREBASE_PROJECT_ID=demo-project
FIREBASE_AUTH_DOMAIN=localhost
FIRESTORE_EMULATOR_HOST=localhost:8080
```