#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

// 1. Định nghĩa các Khóa (Keys) để lưu dữ liệu vào Blockchain
#[contracttype]
pub enum DataKey {
    // Lưu trữ số phiếu của từng ứng viên (Dựa vào ID ứng viên)
    VoteCount(u32), 
    // Đánh dấu xem một địa chỉ ví đã bỏ phiếu hay chưa (Tránh bầu 2 lần)
    HasVoted(Address), 
}

#[contract]
pub struct VotingContract;

#[contractimpl]
impl VotingContract {
    /// Hàm Bỏ Phiếu (vote)
    /// voter: Địa chỉ ví của người bầu
    /// candidate_id: Số báo danh của ứng viên (ví dụ: 1, 2, 3)
    pub fn vote(env: Env, voter: Address, candidate_id: u32) {
        // Bắt buộc người dùng phải ký giao dịch bằng ví của họ
        voter.require_auth();

        // Kiểm tra xem ví này đã bỏ phiếu chưa
        let has_voted_key = DataKey::HasVoted(voter.clone());
        let has_voted: bool = env.storage().instance().get(&has_voted_key).unwrap_or(false);
        
        // Nếu đã bầu rồi thì báo lỗi và dừng giao dịch
        if has_voted {
            panic!("Loi: Ban da bo phieu roi, moi nguoi chi duoc bau 1 lan!");
        }

        // Lấy số phiếu hiện tại của ứng viên, nếu chưa có ai bầu thì mặc định là 0
        let vote_count_key = DataKey::VoteCount(candidate_id);
        let mut current_votes: u32 = env.storage().instance().get(&vote_count_key).unwrap_or(0);
        
        // Cộng thêm 1 phiếu
        current_votes += 1;

        // Lưu số phiếu mới của ứng viên lên Blockchain
        env.storage().instance().set(&vote_count_key, &current_votes);
        
        // Đánh dấu là ví này đã bỏ phiếu để lần sau không được bầu nữa
        env.storage().instance().set(&has_voted_key, &true);
    }

    /// Hàm Xem Số Phiếu (get_votes)
    /// Truyền vào candidate_id để xem ứng viên đó đang có bao nhiêu phiếu
    pub fn get_votes(env: Env, candidate_id: u32) -> u32 {
        // Đọc dữ liệu từ Blockchain, nếu ứng viên chưa có phiếu nào thì trả về 0
        env.storage().instance().get(&DataKey::VoteCount(candidate_id)).unwrap_or(0)
    }
}