# Title
Simple Voting DAO (Transparent Voting System)

# Description
In many university clubs and local communities, paper-based or centralized digital voting systems lack transparency and are vulnerable to manipulation. I built this project to solve that problem. By leveraging the Stellar blockchain and Soroban smart contracts, this dApp ensures that every vote is publicly verifiable, immutable, and completely fair.

# Features
- **Secure Voting:** Users can cast a vote for their preferred candidate using the candidate's ID.
- **Sybil Resistance (No Double Voting):** The smart contract strictly enforces a "one-wallet-one-vote" rule. Once a wallet address has voted, it cannot vote again.
- **Transparent Counting:** Anyone can query the contract to see the exact, real-time vote count for any candidate without paying gas fees.

# Contract
Contract link:  https://stellar.expert/explorer/testnet/contract/CBTM47VGFFMHFXZLMNQQOVJTJB234CW6KRU56GLWHQIV34DATXJAWZN4

Contract's screenshot:
<img width="1920" height="1080" alt="deploy" src="https://github.com/user-attachments/assets/c7978cee-6e2e-4205-b7c0-ba6a21600cf9" />

# Future scopes
- Build a user-friendly Frontend (UI) using React.js and connect it with Freighter wallet.
- Add an `add_candidate` function so admins can register new candidates on-chain.
- Implement a time-lock feature (voting deadline) so the poll automatically closes after a certain date.

# Profile
- **Name:** Nguyễn Khánh Linh 
- **Skills:** [e.g., Rust, Blockchain enthusiast, Web Development]
- **Socials:** 
