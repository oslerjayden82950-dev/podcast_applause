#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Map, Symbol, Vec};

#[contract]
pub struct PodcastApplause;

/// A single applause record for a podcast episode.
#[derive(Clone)]
#[contracttype]
pub struct Applause {
    pub listener: Address,
    pub episode_id: Symbol,
    pub tip_amount: u32,
    pub comment_hash: u32,
    pub timestamp: u32,
    pub active: bool,
}

/// All storage keys used by the contract.
#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    /// Global monotonically increasing applause id.
    ApplauseCount,
    /// Number of distinct episode ids that have ever received applause.
    EpisodeCount,
    /// Persisted applause record: (episode_id, applause_id).
    Applause(Symbol, u32),
    /// Active applause count per episode.
    EpisodeTotal(Symbol),
    /// Accumulated tip amount per episode.
    EpisodeTipTotal(Symbol),
    /// Unique listener set per episode.
    EpisodeListeners(Symbol),
    /// Applause ids registered for an episode.
    EpisodeApplauses(Symbol),
    /// Global list of all episode ids that have ever received applause.
    Episodes,
}

#[contractimpl]
impl PodcastApplause {
    /// Record an applause from a listener to a podcast episode.
    ///
    /// The listener must authorize the call with `require_auth`. The contract
    /// persists a new `Applause` record tagged with the `episode_id`, a
    /// `tip_amount`, and a `comment_hash` (a hash of the listener's optional
    /// off-chain comment). Totals and the unique-listener set for the episode
    /// are updated automatically. Returns the newly assigned `applause_id`.
    pub fn applaud(
        env: Env,
        listener: Address,
        episode_id: Symbol,
        tip_amount: u32,
        comment_hash: u32,
    ) -> u32 {
        listener.require_auth();

        if tip_amount == 0 {
            panic!("Tip amount must be positive");
        }

        // Allocate next global applause id.
        let applause_id: u32 = env
            .storage()
            .instance()
            .get(&DataKey::ApplauseCount)
            .unwrap_or(0u32)
            + 1;
        env.storage()
            .instance()
            .set(&DataKey::ApplauseCount, &applause_id);

        let timestamp = env.ledger().timestamp() as u32;

        let applause = Applause {
            listener: listener.clone(),
            episode_id: episode_id.clone(),
            tip_amount,
            comment_hash,
            timestamp,
            active: true,
        };

        // Persist applause record.
        env.storage().persistent().set(
            &DataKey::Applause(episode_id.clone(), applause_id),
            &applause,
        );

        // Bump episode active-applause count.
        let ep_total: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::EpisodeTotal(episode_id.clone()))
            .unwrap_or(0u32);
        env.storage().persistent().set(
            &DataKey::EpisodeTotal(episode_id.clone()),
            &(ep_total + 1),
        );

        // Accumulate tip total for the episode.
        let ep_tip: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::EpisodeTipTotal(episode_id.clone()))
            .unwrap_or(0u32);
        env.storage().persistent().set(
            &DataKey::EpisodeTipTotal(episode_id.clone()),
            &(ep_tip + tip_amount),
        );

        // Register the listener in the per-episode unique-listener set.
        let mut listeners: Map<Address, bool> = env
            .storage()
            .persistent()
            .get(&DataKey::EpisodeListeners(episode_id.clone()))
            .unwrap_or(Map::new(&env));
        if !listeners.get(listener.clone()).unwrap_or(false) {
            listeners.set(listener.clone(), true);
            env.storage().persistent().set(
                &DataKey::EpisodeListeners(episode_id.clone()),
                &listeners,
            );
        }

        // Append the applause id to the episode's applause list.
        let mut ep_list: Vec<u32> = env
            .storage()
            .persistent()
            .get(&DataKey::EpisodeApplauses(episode_id.clone()))
            .unwrap_or(Vec::new(&env));
        ep_list.push_back(applause_id);
        env.storage().persistent().set(
            &DataKey::EpisodeApplauses(episode_id.clone()),
            &ep_list,
        );

        // Register the episode globally the first time it is seen.
        let mut episodes: Vec<Symbol> = env
            .storage()
            .persistent()
            .get(&DataKey::Episodes)
            .unwrap_or(Vec::new(&env));
        let mut already_registered = false;
        for ep in episodes.iter() {
            if ep == episode_id {
                already_registered = true;
                break;
            }
        }
        if !already_registered {
            episodes.push_back(episode_id.clone());
            env.storage()
                .persistent()
                .set(&DataKey::Episodes, &episodes);

            let episode_count: u32 = env
                .storage()
                .instance()
                .get(&DataKey::EpisodeCount)
                .unwrap_or(0u32);
            env.storage()
                .instance()
                .set(&DataKey::EpisodeCount, &(episode_count + 1));
        }

        applause_id
    }

    /// Withdraw a previously recorded applause.
    ///
    /// Only the original listener (verified by `require_auth` and address
    /// match) may withdraw, and the applause must still be active. The
    /// applause is marked inactive and both the per-episode applause count
    /// and the per-episode tip total are decremented. Returns `true` on
    /// success.
    pub fn withdraw_applause(
        env: Env,
        listener: Address,
        episode_id: Symbol,
        applause_id: u32,
    ) -> bool {
        listener.require_auth();

        let key = DataKey::Applause(episode_id.clone(), applause_id);
        let mut applause: Applause = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or_else(|| panic!("Applause not found"));

        if applause.listener != listener {
            panic!("Not the original applauder");
        }
        if !applause.active {
            panic!("Applause already withdrawn");
        }

        applause.active = false;
        env.storage().persistent().set(&key, &applause);

        // Decrement active applause count for the episode.
        let ep_total: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::EpisodeTotal(episode_id.clone()))
            .unwrap_or(0u32);
        if ep_total > 0 {
            env.storage().persistent().set(
                &DataKey::EpisodeTotal(episode_id.clone()),
                &(ep_total - 1),
            );
        }

        // Decrement tip total for the episode.
        let ep_tip: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::EpisodeTipTotal(episode_id.clone()))
            .unwrap_or(0u32);
        let new_tip = if ep_tip >= applause.tip_amount {
            ep_tip - applause.tip_amount
        } else {
            0
        };
        env.storage()
            .persistent()
            .set(&DataKey::EpisodeTipTotal(episode_id.clone()), &new_tip);

        true
    }

    /// Get the total number of active applauses recorded for an episode.
    pub fn get_episode_total(env: Env, episode_id: Symbol) -> u32 {
        env.storage()
            .persistent()
            .get(&DataKey::EpisodeTotal(episode_id))
            .unwrap_or(0u32)
    }

    /// Get the count of unique listeners who have applauded an episode.
    pub fn get_listener_count(env: Env, episode_id: Symbol) -> u32 {
        let listeners: Map<Address, bool> = env
            .storage()
            .persistent()
            .get(&DataKey::EpisodeListeners(episode_id))
            .unwrap_or(Map::new(&env));
        listeners.len()
    }

    /// Get the number of registered episode ids capped by `limit`.
    ///
    /// This is a count view intended to support paginated retrieval of the
    /// most popular episodes from a frontend. The full sorted leaderboard is
    /// left to the indexing layer / future scope.
    pub fn list_top_episodes(env: Env, limit: u32) -> u32 {
        let episode_count: u32 = env
            .storage()
            .instance()
            .get(&DataKey::EpisodeCount)
            .unwrap_or(0u32);
        if episode_count < limit {
            episode_count
        } else {
            limit
        }
    }

    /// View a single applause record. Returns the `tip_amount` for the
    /// `(episode_id, applause_id)` pair, or `0` if the applause has been
    /// withdrawn.
    pub fn get_applause(env: Env, episode_id: Symbol, applause_id: u32) -> u32 {
        let applause: Applause = env
            .storage()
            .persistent()
            .get(&DataKey::Applause(episode_id, applause_id))
            .unwrap_or_else(|| panic!("Applause not found"));
        if applause.active {
            applause.tip_amount
        } else {
            0
        }
    }
}
