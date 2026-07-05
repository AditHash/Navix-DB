import numpy as np


def cosine_similarity(vec1, vec2):
    """
    Calculate cosine similarity between two vectors.
    Returns float between -1 and 1 (typically 0 to 1 for embeddings).
    """
    dot_product = np.dot(vec1, vec2)
    magnitude_vec1 = np.linalg.norm(vec1)
    magnitude_vec2 = np.linalg.norm(vec2)

    if magnitude_vec1 == 0 or magnitude_vec2 == 0:
        return 0
    
    return dot_product  / (magnitude_vec1 * magnitude_vec2)