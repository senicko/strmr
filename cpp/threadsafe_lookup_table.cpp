#include <algorithm>
#include <cstddef>
#include <functional>
#include <list>
#include <map>
#include <memory>
#include <mutex>
#include <shared_mutex>
#include <utility>
#include <vector>

namespace lookup_table {
template <typename Key, typename Value, typename Hash = std::hash<Key>>
class threadsafe_lookup_table {
private:
    class bucket_type {
    private:
        typedef std::pair<Key, Value> bucket_value;
        typedef std::list<bucket_value> bucket_data;
        typedef typename bucket_data::iterator bucket_iterator;
        typedef typename bucket_data::const_iterator bucket_const_iterator;

        bucket_data data;
        mutable std::shared_mutex mutex;

        // Const overload: data.begin()/end() yield const_iterators in a const
        // member, which cannot convert to bucket_iterator.
        bucket_const_iterator find_entry_for(Key const& key) const
        {
            return std::find_if(data.begin(), data.end(),
                [&](bucket_value const& entry) { return entry.first == key; });
        }

        bucket_iterator find_entry_for(Key const& key)
        {
            return std::find_if(data.begin(), data.end(),
                [&](bucket_value const& entry) { return entry.first == key; });
        }

        std::unique_lock<std::shared_mutex> lock_exclusive() const
        {
            return std::unique_lock<std::shared_mutex>(mutex);
        }

        void copy_entries_into(std::map<Key, Value>& dest) const
        {
            for (bucket_value const& entry : data) {
                dest.insert(entry);
            }
        }

        friend class threadsafe_lookup_table;

    public:
        Value value_for(Key const& key, Value const& default_value) const
        {
            std::shared_lock lock(mutex);
            bucket_const_iterator const found_entry = find_entry_for(key);

            return found_entry == data.end() ? default_value
                                             : found_entry->second;
        }

        void add_or_update_mapping(Key const& key, Value const& value)
        {
            std::unique_lock lock(mutex);
            bucket_iterator const found_entry = find_entry_for(key);

            if (found_entry == data.end()) {
                data.push_back(bucket_value(key, value));
            } else {
                found_entry->second = value;
            }
        }

        void remove_mapping(Key const& key)
        {
            std::unique_lock lock(mutex);
            bucket_iterator const found_entry = find_entry_for(key);

            if (found_entry != data.end()) {
                data.erase(found_entry);
            }
        }
    };

    std::vector<std::unique_ptr<bucket_type>> buckets;
    Hash hasher;

    bucket_type& get_bucket(Key const& key) const
    {
        std::size_t const bucket_index = hasher(key) % buckets.size();
        return *buckets[bucket_index];
    }

public:
    typedef Key key_type;
    typedef Value mapped_type;
    typedef Hash hash_type;

    threadsafe_lookup_table(
        unsigned num_buckets = 19, Hash const& hasher_ = Hash())
        : buckets(num_buckets)
        , hasher(hasher_)
    {
        for (unsigned i = 0; i < num_buckets; ++i) {
            buckets[i] = std::make_unique<bucket_type>();
        }
    }

    threadsafe_lookup_table(threadsafe_lookup_table const& other) = delete;
    threadsafe_lookup_table& operator=(threadsafe_lookup_table const& other)
        = delete;

    Value value_for(Key const& key, Value const& default_value = Value()) const
    {
        return get_bucket(key).value_for(key, default_value);
    }

    void add_or_update_mapping(Key const& key, Value const& value)
    {
        get_bucket(key).add_or_update_mapping(key, value);
    }

    std::map<Key, Value> get_map() const
    {
        std::vector<std::unique_lock<std::shared_mutex>> locks;
        locks.reserve(buckets.size());

        for (unsigned i = 0; i < buckets.size(); ++i) {
            locks.push_back(buckets[i]->lock_exclusive());
        }

        std::map<Key, Value> res;

        for (unsigned i = 0; i < buckets.size(); ++i) {
            buckets[i]->copy_entries_into(res);
        }

        return res;
    }

    void remove_mapping(Key const& key) { get_bucket(key).remove_mapping(key); }
};
}

int main()
{
    lookup_table::threadsafe_lookup_table<int, int> table;

    int const key = 2;
    int const value = 10;

    table.add_or_update_mapping(key, value);

    if (table.value_for(key) != value) {
        return 1;
    }

    table.add_or_update_mapping(key, 20);
    if (table.value_for(key) != 20) {
        return 2;
    }

    std::map<int, int> snapshot = table.get_map();
    if (snapshot.size() != 1 || snapshot[key] != 20) {
        return 3;
    }

    table.remove_mapping(key);
    if (table.value_for(key, -1) != -1) {
        return 4;
    }

    return 0;
}
