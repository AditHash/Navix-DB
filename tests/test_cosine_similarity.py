import sys
sys.path.insert(0, '.')

import numpy as np
from src.cosine_similarity import cosine_similarity

# Test 1: Identical vectors (should be 1.0)
v1 = np.array([1.0, 0.0])
v2 = np.array([1.0, 0.0])
print(f"Test 1 - Identical vectors: {cosine_similarity(v1, v2)}")  # Should print ~1.0

# Test 2: Perpendicular vectors (should be ~0.0)
v3 = np.array([1.0, 0.0])
v4 = np.array([0.0, 1.0])
print(f"Test 2 - Perpendicular vectors: {cosine_similarity(v3, v4)}")  # Should print ~0.0


# Test 3: Similar Vectors (should be ~0.99)
v5 = np.array([0.8, 0.2, 0.1])
v6 = np.array([0.7, 0.25, 0.15])
print(f"Test 2 - Similar vectors: {cosine_similarity(v5, v6):.2f}")  # Should print ~0.99

print("\n✅ All tests done!")